//! # STM32F105RB VCU Port
//!
//! Concrete hardware adapters for the STM32F105RB-based VCU board.
//!
//! ## Architecture
//!
//! This crate sits in the `ports/stm32` layer of the hexagonal architecture.
//! It implements the BSP traits (`CanBus`, `VcuIo`, `CellularModem`) defined in
//! the `bsp` crate and wires them to `embassy-stm32` 0.2.0 HAL types.
//!
//! ## Pin Mapping
//!
//! | Signal           | Pin   | Direction | Notes                         |
//! |------------------|-------|-----------|-------------------------------|
//! | CAN1 RX          | PB8   | Input     | Remapped via AFIO             |
//! | CAN1 TX          | PB9   | Output    | Remapped via AFIO             |
//! | CAN2 RX          | PB12  | Input     |                               |
//! | CAN2 TX          | PB13  | Output    |                               |
//! | Immobilizer out  | PC1   | Output    | Low = locked (active-low relay)|
//! | Ignition in      | PA0   | Input     | High = on                     |
//! | Tamper PCB       | PC13  | Input     | Low = tamper (pull-up)        |
//! | Tamper connector | PB6   | Input     | Low = tamper (pull-up)        |
//!
//! ## No Modem
//!
//! This board is the **control-only** VCU. It has no cellular modem. The
//! `CellularModem` implementation is a compile-time no-op (`NullModem`) that
//! always returns an error, ensuring the telemetry publisher path is never
//! exercised on this hardware.

#![no_std]
#![feature(impl_trait_in_assoc_type)]

use bsp::can::{CanBus, CanFrame};
use bsp::comms::{CellularModem, SimStatus};
use bsp::io::VcuIo;

use embassy_stm32::bind_interrupts;
// In embassy-stm32 0.2.0, bxcan types are re-exported from can directly
// via the cfg_attr(_version) alias. Do NOT use ::can::bxcan::{...}.
use embassy_stm32::can::filter::Mask32;
use embassy_stm32::can::{Can, CanRx, CanTx, Fifo};
use embassy_stm32::can::{ExtendedId, Frame, Id, StandardId};
use embassy_stm32::exti::ExtiInput;
use embassy_stm32::gpio::{Input, Level, Output, Pin, Pull, Speed};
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

/// Channel through which received CAN frames are delivered to `Stm32CanBus::receive()`.
///
/// Both CAN1-RX and CAN2-RX tasks write into this inbox. The BSP consumer
/// reads from it via `CanBus::receive()`. Capacity 50 matches the VCU firmware.
static CAN_INBOX: Channel<CriticalSectionRawMutex, CanFrame, 50> = Channel::new();

/// Channel for CAN1 outbound frames (sent by `CanBus::send()`).
static CAN1_OUTBOX: Channel<CriticalSectionRawMutex, Frame, 50> = Channel::new();

// ─── CAN Bus ──────────────────────────────────────────────────────────────────

/// Concrete CAN bus driver for the STM32F105RB VCU board.
///
/// Wraps both CAN1 (500 kbit/s) and CAN2 (250 kbit/s) behind a single
/// [`CanBus`] interface. Internally uses two embassy tasks for each
/// RX and TX path, bridged through static channels.
pub struct Stm32CanBus;

impl CanBus for Stm32CanBus {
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

/// Convert a platform-agnostic [`CanFrame`] to a `bxcan::Frame`.
fn can_frame_to_bxcan(frame: &CanFrame) -> Option<Frame> {
    let id: embedded_can::Id = if frame.is_extended {
        ExtendedId::new(frame.id)
            .map(embedded_can::Id::Extended)?
    } else {
        StandardId::new(frame.id as u16)
            .map(embedded_can::Id::Standard)?
    };
    let data = &frame.data[..frame.dlc];
    Some(Frame::new_data(id, data).ok()?)
}

/// Convert a `bxcan::Frame` to a platform-agnostic [`CanFrame`].
fn bxcan_frame_to_can(frame: &Frame) -> CanFrame {
    let (id, is_extended) = match frame.id() {
        embedded_can::Id::Standard(id) => (id.as_raw() as u32, false),
        embedded_can::Id::Extended(id) => (id.as_raw(), true),
    };

    let raw = frame.data();
    let mut data = [0u8; 8];
    let dlc = raw.len().min(8);
    data[..dlc].copy_from_slice(&raw[..dlc]);

    CanFrame { id, is_extended, data, dlc }
}

// ─── CAN background tasks ─────────────────────────────────────────────────────

/// Receives frames from CAN1 and forwards them to the shared inbox.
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

/// Receives frames from CAN2 and forwards them to the shared inbox.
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

/// Drains CAN1_OUTBOX and transmits each frame over CAN1.
#[embassy_executor::task]
async fn can1_tx_task(mut tx: CanTx<'static>) {
    loop {
        let frame = CAN1_OUTBOX.receive().await;
        tx.write(&frame).await;
    }
}

/// Periodically sends BMS data-request RTR frames on both CAN buses.
///
/// Mirrors the `send_rtrs()` task in `vcu-firmware`. The BMS must receive
/// these polling frames to start broadcasting battery telemetry.
#[embassy_executor::task]
async fn send_rtrs_task(
    mut can1_tx: CanTx<'static>,
    mut can2_tx: CanTx<'static>,
) {
    const RTR_PERIOD: embassy_time::Duration = embassy_time::Duration::from_secs(1);

    let motor_keepalive = Frame::new_remote(
        ExtendedId::new(0x1026105A).expect("out of range for 29-bit integer"),
        8,
    ).expect("valid motor keepalive frame");

    // BMS polling frames — standard IDs 256–275 (20 requests, matching vcu-firmware)
    let bms_requests: [Frame; 20] = core::array::from_fn(|i| {
        Frame::new_data(
            StandardId::new(256 + i as u16).expect("out of range for 11-bit integer"),
            &[],
        ).expect("valid BMS request frame")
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

// ─── VCU IO ───────────────────────────────────────────────────────────────────

/// Concrete GPIO driver for the STM32F105RB VCU board.
///
/// Pin mapping (from `vcu-firmware/vcu/src/board.rs`):
///
/// | Signal          | Pin  | Direction | Active Level |
/// |-----------------|------|-----------|--------------| 
/// | Immobilizer out | PC1  | Output    | Low = locked |
/// | Ignition in     | PA0  | Input     | High = on    |
/// | Tamper PCB      | PC13 | Input     | Low = tamper |
/// | Tamper connector| PB6  | Input     | Low = tamper |
pub struct Stm32VcuIo {
    immobilize:  Output<'static>,
    ignition:    ExtiInput<'static>,
    tamper_pcb:  ExtiInput<'static>,
    tamper_conn: ExtiInput<'static>,
}

impl VcuIo for Stm32VcuIo {
    type Error = ();

    async fn ignition(&self) -> Result<bool, Self::Error> {
        // IGN_IN (PA0) — high when ignition is on.
        Ok(self.ignition.is_high())
    }

    async fn lock(&self) -> Result<bool, Self::Error> {
        // IM_OUT (PC1) — the relay is locked when the pin is LOW (active-low relay).
        Ok(self.immobilize.is_set_low())
    }

    async fn tamper_box(&self) -> Result<bool, Self::Error> {
        // TAMPER_PCB (PC13) — pulled up, low when tamper switch is activated.
        Ok(self.tamper_pcb.is_low())
    }

    async fn tamper_connector(&self) -> Result<bool, Self::Error> {
        // TAMPER_CONN (PB6) — pulled up, low when connector tamper is activated.
        Ok(self.tamper_conn.is_low())
    }

    async fn set_immobilizer(&mut self, active: bool) -> Result<(), Self::Error> {
        // IM_OUT (PC1) — drive LOW to lock (active-low relay logic).
        if active {
            self.immobilize.set_low();
        } else {
            self.immobilize.set_high();
        }
        Ok(())
    }
}

// ─── Null Modem ───────────────────────────────────────────────────────────────

/// A modem implementation that always fails.
///
/// The VCU board has no cellular modem. The `NullModem` satisfies the
/// `CellularModem` bound in `start_business_logic` without doing anything.
pub struct NullModem;

impl CellularModem for NullModem {
    type Error = ();

    async fn activate(&mut self) -> Result<(), Self::Error> {
        defmt::warn!("NullModem: no modem fitted on STM32 VCU board");
        Err(())
    }

    async fn deactivate(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn wait_for_registration(&mut self) -> Result<(), Self::Error> {
        Err(())
    }

    async fn send_sms(&mut self, _number: &str, _message: &str) -> Result<(), Self::Error> {
        defmt::warn!("NullModem: SMS not supported on STM32 VCU board");
        Err(())
    }

    async fn check_sim_status(&mut self) -> Result<SimStatus, Self::Error> {
        // No modem fitted — always report not detected so the caller can skip SIM logic.
        Err(())
    }
}

// ─── Hardware bundle ──────────────────────────────────────────────────────────

/// Owned bundle of all STM32F105RB VCU hardware peripherals.
pub struct Stm32Hardware {
    pub modem:   NullModem,
    pub can_bus: Stm32CanBus,
    pub vcu_io:  Stm32VcuIo,
}

// ─── Factory ──────────────────────────────────────────────────────────────────

/// Initialise all STM32F105RB peripherals and return them as an owned bundle.
///
/// # What this does
///
/// 1. Calls `embassy_stm32::init()` to claim the peripheral singleton.
/// 2. Remaps CAN1 to PB8/PB9 via AFIO (matching the VCU PCB schematic).
/// 3. Configures CAN1 at 500 kbit/s and CAN2 at 250 kbit/s.
/// 4. Sets up CAN accept-all filters (frames are filtered in `can_logic/`).
/// 5. Spawns background RX/TX tasks into the provided executor spawner.
/// 6. Configures GPIO inputs/outputs with correct pull resistors.
pub fn init_hardware(spawner: embassy_executor::Spawner) -> Stm32Hardware {
    let p = embassy_stm32::init(Default::default());

    // ── CAN remapping ──────────────────────────────────────────────────────────
    // Remap CAN1 to PB8 (RX) / PB9 (TX) — matching the VCU PCB.
    stm32_metapac::AFIO
        .mapr()
        .modify(|r| r.set_can1_remap(0b10));

    // ── CAN peripheral init ────────────────────────────────────────────────────
    static CAN1_CELL: StaticCell<Can<'static>> = StaticCell::new();
    static CAN2_CELL: StaticCell<Can<'static>> = StaticCell::new();

    let can1 = CAN1_CELL.init(Can::new(p.CAN1, p.PB8, p.PB9, Irqs));
    let can2 = CAN2_CELL.init(Can::new(p.CAN2, p.PB12, p.PB13, Irqs));

    can1.set_bitrate(500_000);
    can2.set_bitrate(250_000);

    // Accept-all filters — business logic in can_logic/ does the frame dispatch.
    can1.modify_filters()
        .enable_bank(0, Fifo::Fifo0, Mask32::accept_all())
        .enable_bank(1, Fifo::Fifo1, Mask32::accept_all());
    // CAN2 slave filter banks (14–15) configured through CAN1.
    can1.modify_filters()
        .slave_filters()
        .enable_bank(14, Fifo::Fifo0, Mask32::accept_all())
        .enable_bank(15, Fifo::Fifo1, Mask32::accept_all());

    let (can1_tx, can1_rx) = can1.split();
    let (_, can2_rx) = can2.split();

    // ── Spawn background CAN tasks ─────────────────────────────────────────────
    spawner.must_spawn(can1_rx_task(can1_rx));
    spawner.must_spawn(can2_rx_task(can2_rx));
    spawner.must_spawn(can1_tx_task(can1_tx));

    // ── GPIO init ─────────────────────────────────────────────────────────────
    // IM_OUT (PC1) — start HIGH (relay open = unlocked).
    let immobilize = Output::new(p.PC1, Level::High, Speed::Low);
    // IGN_IN (PA0) — no pull (external pull on PCB).
    // ExtiInput::new(pin, exti_channel, pull) in embassy-stm32 0.2.0
    let ignition = ExtiInput::new(p.PA0, p.EXTI0, Pull::None);
    // TAMPER_PCB (PC13) — pull-up; low = tamper detected.
    let tamper_pcb = ExtiInput::new(p.PC13, p.EXTI13, Pull::Up);
    // TAMPER_CONN (PB6) — pull-up; low = tamper detected.
    let tamper_conn = ExtiInput::new(p.PB6, p.EXTI6, Pull::Up);

    Stm32Hardware {
        modem: NullModem,
        can_bus: Stm32CanBus,
        vcu_io: Stm32VcuIo {
            immobilize,
            ignition,
            tamper_pcb,
            tamper_conn,
        },
    }
}
