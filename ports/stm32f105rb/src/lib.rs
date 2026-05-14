//! # STM32F105RB Port
//!
//! Concrete hardware adapters for the STM32F105RB microcontroller.
//!
//! ## Architecture
//!
//! This crate sits in the `ports/stm32f105rb` layer of the hexagonal
//! architecture. It implements the BSP traits (`CanBus`, `VcuIo`,
//! `CellularModem`) defined in the `bsp` crate and wires them to
//! `embassy-stm32` 0.2.0 HAL types.
//!
//! ## Pin Mapping
//!
//! | Signal      | Pin   | Direction | Notes                     |
//! |-------------|-------|-----------|---------------------------|
//! | CAN1 RX     | PB8   | Input     | Remapped via AFIO         |
//! | CAN1 TX     | PB9   | Output    | Remapped via AFIO         |
//! | CAN2 RX     | PB12  | Input     |                           |
//! | CAN2 TX     | PB13  | Output    |                           |
//! | PC1 out     | PC1   | Output    | Active-low relay          |
//! | PA0 in      | PA0   | Input     | High = on                 |
//! | PC13 in     | PC13  | Input     | Low = active (pull-up)    |
//! | PB6 in      | PB6   | Input     | Low = active (pull-up)    |
//!
//! ## No Modem
//!
//! The STM32F105RB has no cellular modem. [`Stm32F105Modem`] satisfies the
//! `CellularModem` bound while always returning errors, ensuring the telemetry
//! publisher path is never exercised on this chip.

#![no_std]
#![feature(impl_trait_in_assoc_type)]

use bsp::can::{CanBus, CanFrame};
use bsp::comms::{CellularModem, NullSmsStream, NullTcpStream, SimStatus};
use bsp::gnss::NullGnss;
use bsp::io::VcuIo;
use bsp::motion::NullAccelerometer;
use bsp::storage::AppStorage;

use embassy_stm32::bind_interrupts;
// In embassy-stm32 0.2.0, bxcan types are re-exported from can directly
// via the cfg_attr(_version) alias. Do NOT use ::can::bxcan::{...}.
use embassy_stm32::can::filter::Mask32;
use embassy_stm32::can::{Can, CanRx, CanTx, Fifo};
use embassy_stm32::can::{ExtendedId, Frame, StandardId};
use embassy_stm32::exti::ExtiInput;
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::peripherals::{CAN1, CAN2, PA0, PB12, PB13, PB6, PB8, PB9, PC1, PC13};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use static_cell::StaticCell;

// ─── Interrupt bindings ───────────────────────────────────────────────────────

bind_interrupts!(struct Irqs {
    CAN1_RX0 => embassy_stm32::can::Rx0InterruptHandler<CAN1>;
    CAN1_RX1 => embassy_stm32::can::Rx1InterruptHandler<CAN1>;
    CAN1_SCE => embassy_stm32::can::SceInterruptHandler<CAN1>;
    CAN1_TX  => embassy_stm32::can::TxInterruptHandler<CAN1>;
    CAN2_RX0 => embassy_stm32::can::Rx0InterruptHandler<CAN2>;
    CAN2_RX1 => embassy_stm32::can::Rx1InterruptHandler<CAN2>;
    CAN2_SCE => embassy_stm32::can::SceInterruptHandler<CAN2>;
    CAN2_TX  => embassy_stm32::can::TxInterruptHandler<CAN2>;
});

// ─── Internal channel types ───────────────────────────────────────────────────

/// Inbound CAN frames delivered to [`Stm32F105CanBus::receive`].
static CAN_INBOX: Channel<CriticalSectionRawMutex, CanFrame, 50> = Channel::new();

/// CAN1 outbound frames queued by [`Stm32F105CanBus::send`].
static CAN1_OUTBOX: Channel<CriticalSectionRawMutex, Frame, 50> = Channel::new();

// ─── CAN Bus ──────────────────────────────────────────────────────────────────

/// CAN bus driver for the STM32F105RB.
///
/// Drives CAN1 (500 kbit/s) and CAN2 (250 kbit/s) behind a single [`CanBus`]
/// interface via static RX/TX channels fed by background embassy tasks.
#[derive(Clone, Copy)]
pub struct Stm32F105CanBus;

impl CanBus for Stm32F105CanBus {
    type Error = ();

    async fn send(&self, frame: CanFrame) -> Result<(), Self::Error> {
        let bxcan_frame = can_frame_to_bxcan(&frame).ok_or(())?;
        CAN1_OUTBOX.send(bxcan_frame).await;
        Ok(())
    }

    async fn receive(&self) -> Result<CanFrame, Self::Error> {
        Ok(CAN_INBOX.receive().await)
    }
}

fn can_frame_to_bxcan(frame: &CanFrame) -> Option<Frame> {
    let id: embedded_can::Id = if frame.is_extended {
        ExtendedId::new(frame.id).map(embedded_can::Id::Extended)?
    } else {
        StandardId::new(frame.id as u16).map(embedded_can::Id::Standard)?
    };
    if frame.is_remote {
        Some(Frame::new_remote(id, frame.dlc).ok()?)
    } else {
        let data = &frame.data[..frame.dlc];
        Some(Frame::new_data(id, data).ok()?)
    }
}

fn bxcan_frame_to_can(frame: &Frame) -> CanFrame {
    let (id, is_extended) = match frame.id() {
        embedded_can::Id::Standard(id) => (id.as_raw() as u32, false),
        embedded_can::Id::Extended(id) => (id.as_raw(), true),
    };
    let raw = frame.data();
    let mut data = [0u8; 8];
    let dlc = raw.len().min(8);
    data[..dlc].copy_from_slice(&raw[..dlc]);
    CanFrame {
        id,
        is_extended,
        is_remote: false,
        data,
        dlc,
    }
}

// ─── CAN background tasks ─────────────────────────────────────────────────────

#[embassy_executor::task]
async fn can1_rx_task(mut rx: CanRx<'static>) {
    loop {
        match rx.read().await {
            Ok(envelope) => {
                let frame = bxcan_frame_to_can(&envelope.frame);
                let _ = CAN_INBOX.try_send(frame);
                embassy_futures::yield_now().await;
            }
            Err(_e) => {
                defmt::warn!("CAN1 RX error");
                embassy_time::Timer::after(embassy_time::Duration::from_millis(10)).await;
            }
        }
    }
}

#[embassy_executor::task]
async fn can2_rx_task(mut rx: CanRx<'static>) {
    loop {
        match rx.read().await {
            Ok(envelope) => {
                let frame = bxcan_frame_to_can(&envelope.frame);
                let _ = CAN_INBOX.try_send(frame);
                embassy_futures::yield_now().await;
            }
            Err(_e) => {
                defmt::warn!("CAN2 RX error");
                embassy_time::Timer::after(embassy_time::Duration::from_millis(10)).await;
            }
        }
    }
}

#[embassy_executor::task]
async fn can1_tx_task(mut tx: CanTx<'static>) {
    loop {
        let frame = CAN1_OUTBOX.receive().await;
        tx.write(&frame).await;
    }
}

/// Sends periodic RTR/keepalive frames on CAN1 and CAN2.
#[embassy_executor::task]
async fn send_rtrs_task(mut can1_tx: CanTx<'static>, mut can2_tx: CanTx<'static>) {
    const RTR_PERIOD: embassy_time::Duration = embassy_time::Duration::from_secs(1);

    let motor_keepalive = Frame::new_remote(
        ExtendedId::new(0x1026105A).expect("out of range for 29-bit integer"),
        8,
    )
    .expect("valid motor keepalive frame");

    let bms_requests: [Frame; 20] = core::array::from_fn(|i| {
        Frame::new_data(
            StandardId::new(256 + i as u16).expect("out of range for 11-bit integer"),
            &[],
        )
        .expect("valid BMS request frame")
    });

    loop {
        embassy_time::Timer::after(RTR_PERIOD).await;
        for req in &bms_requests {
            can1_tx.write(req).await;
            can2_tx.write(req).await;
        }
        can1_tx.write(&motor_keepalive).await;
        can2_tx.write(&motor_keepalive).await;
    }
}

// ─── GPIO (VcuIo) ─────────────────────────────────────────────────────────────

/// GPIO driver for the STM32F105RB, implementing the [`VcuIo`] BSP trait.
///
/// | Pin  | Direction | Notes                     |
/// |------|-----------|---------------------------|
/// | PC1  | Output    | Active-low relay (PC1)    |
/// | PA0  | Input     | High = on                 |
/// | PC13 | Input     | Low = active (pull-up)    |
/// | PB6  | Input     | Low = active (pull-up)    |
pub struct Stm32F105Gpio {
    relay_out: Output<'static>,
    input_pa0: ExtiInput<'static>,
    input_pc13: ExtiInput<'static>,
    input_pb6: ExtiInput<'static>,
}

impl VcuIo for Stm32F105Gpio {
    type Error = ();

    async fn ignition(&self) -> Result<bool, Self::Error> {
        Ok(self.input_pa0.is_high())
    }

    async fn lock(&self) -> Result<bool, Self::Error> {
        // Relay is locked when PC1 is LOW (active-low).
        Ok(self.relay_out.is_set_low())
    }

    async fn tamper_box(&self) -> Result<bool, Self::Error> {
        Ok(self.input_pc13.is_low())
    }

    async fn tamper_connector(&self) -> Result<bool, Self::Error> {
        Ok(self.input_pb6.is_low())
    }

    async fn set_immobilizer(&mut self, active: bool) -> Result<(), Self::Error> {
        if active {
            self.relay_out.set_low();
        } else {
            self.relay_out.set_high();
        }
        Ok(())
    }
}

// ─── Modem (absent) ───────────────────────────────────────────────────────────

/// [`CellularModem`] stub for the STM32F105RB, which has no modem fitted.
///
/// All operations return `Err(())` so the telemetry publisher backs off
/// immediately without exercising any real hardware.
pub struct Stm32F105Modem;

impl CellularModem for Stm32F105Modem {
    type Error = ();
    type TcpStream = NullTcpStream;

    async fn activate(&mut self) -> Result<(), Self::Error> {
        defmt::warn!("Stm32F105Modem: no modem on this chip");
        Err(())
    }

    async fn deactivate(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn reset(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_apn(&mut self, _apn: &str) {}

    async fn wait_for_registration(&mut self) -> Result<(), Self::Error> {
        Err(())
    }

    async fn send_sms(&mut self, _number: &str, _message: &str) -> Result<(), Self::Error> {
        Err(())
    }

    async fn check_sim_status(&mut self) -> Result<SimStatus, Self::Error> {
        Err(())
    }

    async fn connect_tcp(&mut self, _host: &str, _port: u16) -> Result<NullTcpStream, ()> {
        Err(())
    }

    async fn get_timestamp(&mut self) -> Result<i64, ()> {
        Err(())
    }
}

// ─── Hardware bundle ──────────────────────────────────────────────────────────

/// Owned bundle of all STM32F105RB hardware drivers.
pub struct Stm32F105Hardware {
    pub modem: Stm32F105Modem,
    pub sms: NullSmsStream,
    pub can_bus: Stm32F105CanBus,
    pub gpio: Stm32F105Gpio,
    pub gnss: NullGnss,
    pub accel: NullAccelerometer,
}

// ─── Factory ──────────────────────────────────────────────────────────────────

/// Initialise all STM32F105RB peripherals and return the hardware bundle.
///
/// 1. `embassy_stm32::init()` — peripheral singletons.
/// 2. AFIO remap — CAN1 to PB8/PB9.
/// 3. CAN1 at 500 kbit/s, CAN2 at 250 kbit/s, accept-all filters.
/// 4. Spawns CAN RX/TX background tasks.
/// 5. GPIO init with correct pull resistors.
pub fn init_hardware(spawner: embassy_executor::Spawner) -> Stm32F105Hardware {
    let p = embassy_stm32::init(Default::default());

    // Remap CAN1 to PB8 (RX) / PB9 (TX).
    stm32_metapac::AFIO
        .mapr()
        .modify(|r| r.set_can1_remap(0b10));

    static CAN1_CELL: StaticCell<Can<'static>> = StaticCell::new();
    static CAN2_CELL: StaticCell<Can<'static>> = StaticCell::new();

    let can1 = CAN1_CELL.init(Can::new(p.CAN1, p.PB8, p.PB9, Irqs));
    let can2 = CAN2_CELL.init(Can::new(p.CAN2, p.PB12, p.PB13, Irqs));

    can1.set_bitrate(500_000);
    can2.set_bitrate(250_000);

    can1.modify_filters()
        .enable_bank(0, Fifo::Fifo0, Mask32::accept_all())
        .enable_bank(1, Fifo::Fifo1, Mask32::accept_all());
    can1.modify_filters()
        .slave_filters()
        .enable_bank(14, Fifo::Fifo0, Mask32::accept_all())
        .enable_bank(15, Fifo::Fifo1, Mask32::accept_all());

    let (can1_tx, can1_rx) = can1.split();
    let (_, can2_rx) = can2.split();

    spawner.must_spawn(can1_rx_task(can1_rx));
    spawner.must_spawn(can2_rx_task(can2_rx));
    spawner.must_spawn(can1_tx_task(can1_tx));

    // PC1 — start HIGH (relay open = not engaged).
    let relay_out = Output::new(p.PC1, Level::High, Speed::Low);
    // PA0 — no pull (external pull on board).
    let input_pa0 = ExtiInput::new(p.PA0, p.EXTI0, Pull::None);
    // PC13 — pull-up; low = active.
    let input_pc13 = ExtiInput::new(p.PC13, p.EXTI13, Pull::Up);
    // PB6  — pull-up; low = active.
    let input_pb6 = ExtiInput::new(p.PB6, p.EXTI6, Pull::Up);

    Stm32F105Hardware {
        modem: Stm32F105Modem,
        sms: NullSmsStream,
        can_bus: Stm32F105CanBus,
        gpio: Stm32F105Gpio {
            relay_out,
            input_pa0,
            input_pc13,
            input_pb6,
        },
        gnss: NullGnss,
        accel: NullAccelerometer,
    }
}

// ─── Storage (none) ───────────────────────────────────────────────────────────

/// No-op [`AppStorage`] for the STM32F105RB, which has no dedicated
/// application flash partition.
///
/// Reads return `T::default()`; writes are discarded.
pub struct Stm32F105Storage<T: Default>(core::marker::PhantomData<T>);

impl<T: Default> Default for Stm32F105Storage<T> {
    fn default() -> Self {
        Self(core::marker::PhantomData)
    }
}

impl<T: Default> AppStorage<T> for Stm32F105Storage<T> {
    type Error = ();

    fn read_application_data(&mut self) -> Result<T, ()> {
        Ok(T::default())
    }

    fn write_application_data(&mut self, _data: &T) -> Result<(), ()> {
        Ok(())
    }
}
