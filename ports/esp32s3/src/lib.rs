//! # ESP32-S3 Hardware Port (`ports/esp32s3`)
//!
//! Concrete implementations of every BSP trait targeting the **ESP32-S3**
//! microcontroller using `esp-hal` and `esp-hal-embassy`.
//!
//! ## Hardware Resources
//!
//! | Resource | Peripheral   | Phase | Purpose                          |
//! |----------|--------------|-------|----------------------------------|
//! | TIMG0    | TIMG0.timer0 | 2     | Embassy time driver              |
//! | TWAI0    | TWAI0        | 2     | CAN Bus @ 500 kbit/s             |
//! | UART0    | UART0        | 4     | Cellular modem AT commands       |
//! | GPIO     | Various      | 3     | Ignition, tamper, relay          |

#![no_std]
// RPITIT (`impl Trait` in trait method return positions) and the
// `embassy_executor::task` macro both require this nightly feature.
#![feature(impl_trait_in_assoc_type)]

use bsp::can::{CanBus, CanFrame};
use bsp::comms::{CellularModem, SimStatus};
use bsp::io::VcuIo;

use eg915u::modem::Modem;
use elevate_board_esp::boards::a4c::{Board, ImmobilizePin};
use elevate_firmware_esp::modem::{ModemPins, UarteComponents};
use embassy_executor::Spawner;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embedded_can::Frame as _;
use esp_hal::gpio::Input;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::twai::{BaudRate, EspTwaiFrame, TwaiConfiguration, TwaiMode, TwaiRx, TwaiTx};
use esp_hal::Async;

// ─── CAN Static Channels ──────────────────────────────────────────────────────

/// Frames arriving from the bus (can_rx_task → application).
static CAN_INBOX: Channel<CriticalSectionRawMutex, EspTwaiFrame, 16> = Channel::new();
/// Frames waiting to transmit (application → can_tx_task).
static CAN_OUTBOX: Channel<CriticalSectionRawMutex, EspTwaiFrame, 16> = Channel::new();

// ─── CAN Background Tasks ─────────────────────────────────────────────────────

#[embassy_executor::task]
async fn can_rx_task(mut rx: TwaiRx<'static, Async>) {
    loop {
        match rx.receive_async().await {
            Ok(frame) => {
                // Drop oldest if inbox is full — application always wants the
                // freshest frame, not a backlog of stale data.
                let _ = CAN_INBOX.try_send(frame);
            }
            Err(_) => {
                embassy_time::Timer::after(embassy_time::Duration::from_millis(10)).await;
            }
        }
    }
}

#[embassy_executor::task]
async fn can_tx_task(mut tx: TwaiTx<'static, Async>) {
    loop {
        let frame = CAN_OUTBOX.receive().await;
        // Errors are transient bus faults; the next frame will retry naturally.
        let _ = tx.transmit_async(&frame).await;
    }
}

// ─── Frame Conversion ─────────────────────────────────────────────────────────

fn can_to_esp(frame: CanFrame) -> Option<EspTwaiFrame> {
    let id: esp_hal::twai::Id = if frame.is_extended {
        esp_hal::twai::ExtendedId::new(frame.id)?.into()
    } else {
        esp_hal::twai::StandardId::new(frame.id as u16)?.into()
    };
    EspTwaiFrame::new(id, &frame.data[..frame.dlc])
}

fn esp_to_can(frame: EspTwaiFrame) -> CanFrame {
    let (id, is_extended) = match frame.id() {
        embedded_can::Id::Standard(s) => (s.as_raw() as u32, false),
        embedded_can::Id::Extended(e) => (e.as_raw(), true),
    };
    let src = frame.data();
    let dlc = src.len().min(8);
    let mut data = [0u8; 8];
    data[..dlc].copy_from_slice(&src[..dlc]);
    CanFrame { id, is_extended, data, dlc }
}

// ─── Modem ────────────────────────────────────────────────────────────────────

/// Concrete modem driver binding for the ESP32-S3.
///
/// Wraps an `eg915u::modem::Modem` backed by the EG915U LTE module connected
/// via UART0 on the roam-edge-xl a4c board.
pub struct Esp32S3Modem {
    inner: Modem<'static, ModemPins>,
}

impl CellularModem for Esp32S3Modem {
    type Error = ();

    async fn activate(&mut self) -> Result<(), ()> {
        self.inner.activate().await.map_err(|_| ())
    }

    async fn deactivate(&mut self) -> Result<(), ()> {
        self.inner.deactivate().await;
        Ok(())
    }

    async fn wait_for_registration(&mut self) -> Result<(), ()> {
        self.inner.wait_for_registration().await.map_err(|_| ())
    }

    async fn send_sms(&mut self, number: &str, message: &str) -> Result<(), ()> {
        self.inner.send_sms(number, message).await.map_err(|_| ())
    }

    async fn check_sim_status(&mut self) -> Result<SimStatus, ()> {
        match self.inner.query_iccid().await {
            Ok(_) => Ok(SimStatus::Ready),
            Err(_) => Ok(SimStatus::NotDetected),
        }
    }
}

// ─── CAN Bus ──────────────────────────────────────────────────────────────────

/// Concrete CAN bus driver for the ESP32-S3.
///
/// Delegates all I/O to the static [`CAN_INBOX`]/[`CAN_OUTBOX`] channels
/// that are fed by [`can_rx_task`] and [`can_tx_task`] spawned in
/// [`init_hardware`].
pub struct Esp32S3CanBus;

impl CanBus for Esp32S3CanBus {
    type Error = ();

    async fn send(&self, frame: CanFrame) -> Result<(), ()> {
        let esp_frame = can_to_esp(frame).ok_or(())?;
        CAN_OUTBOX.send(esp_frame).await;
        Ok(())
    }

    async fn receive(&self) -> Result<CanFrame, ()> {
        Ok(esp_to_can(CAN_INBOX.receive().await))
    }
}

// ─── VCU IO ───────────────────────────────────────────────────────────────────

/// Concrete GPIO driver for the ESP32-S3 VCU IO pins.
///
/// Pin mapping (roam-edge-xl a4c board):
///
/// | Signal      | GPIO | Direction | Active | Notes                    |
/// |-------------|------|-----------|--------|--------------------------|
/// | Ignition ACC| 35   | Input     | High   | ACC line from vehicle    |
/// | Immobilizer | 36   | Output    | Low    | Relay enable (active-low)|
///
/// Tamper inputs are not wired on this board revision; `tamper_box` and
/// `tamper_connector` always return `Ok(false)`.
pub struct Esp32S3VcuIo {
    ignition:      Input<'static>,
    immobilize_pin: ImmobilizePin,
}

impl VcuIo for Esp32S3VcuIo {
    type Error = ();

    async fn ignition(&self) -> Result<bool, ()> {
        Ok(self.ignition.is_high())
    }

    async fn lock(&self) -> Result<bool, ()> {
        Ok(self.immobilize_pin.is_immobilized())
    }

    async fn tamper_box(&self) -> Result<bool, ()> {
        // No tamper pin on this board revision.
        Ok(false)
    }

    async fn tamper_connector(&self) -> Result<bool, ()> {
        // No tamper pin on this board revision.
        Ok(false)
    }

    async fn set_immobilizer(&mut self, active: bool) -> Result<(), ()> {
        if active {
            self.immobilize_pin.immobilize();
        } else {
            self.immobilize_pin.mobilize();
        }
        Ok(())
    }
}

// ─── Hardware Bundle ──────────────────────────────────────────────────────────

/// Owned bundle of all ESP32-S3 hardware drivers.
///
/// Constructed once in `main` by [`init_hardware`] and immediately
/// decomposed into the three domain contexts.
pub struct Esp32S3Hardware {
    pub modem:   Esp32S3Modem,
    pub can_bus: Esp32S3CanBus,
    pub vcu_io:  Esp32S3VcuIo,
}

// ─── Factory ──────────────────────────────────────────────────────────────────

/// Initialise all ESP32-S3 peripherals and return the hardware bundle.
///
/// Call once from the embassy main task and pass the `spawner` directly:
///
/// ```no_run
/// async fn main(spawner: Spawner) {
///     let hw = ports_esp32s3::init_hardware(spawner).await;
/// }
/// ```
///
/// Performs five steps in order:
/// 1. `esp_hal::init()` — system clocks, interrupt controller, peripheral singletons.
/// 2. `Board::build()` — allocates GPIO pins for the roam-edge-xl a4c board.
/// 3. `esp_hal_embassy::init()` — wires TIMG0 timer 0 as the embassy time driver.
/// 4. TWAI init at 500 kbit/s — splits into RX/TX and spawns background tasks.
/// 5. `spawn_modem!` — initialises the EG915U LTE modem on UART0 and spawns
///    four async pump tasks for AT command processing.
pub async fn init_hardware(spawner: Spawner) -> Esp32S3Hardware {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    let board = Board::build(peripherals);

    let timg0 = TimerGroup::new(board.TIMG0);
    esp_hal_embassy::init(timg0.timer0);

    let can_config = TwaiConfiguration::new(
        board.TWAI0,
        board.can_pins.rx,
        board.can_pins.tx,
        BaudRate::B500K,
        TwaiMode::Normal,
    );
    let (can_rx, can_tx) = can_config.into_async().start().split();

    spawner.must_spawn(can_rx_task(can_rx));
    spawner.must_spawn(can_tx_task(can_tx));

    let uarte_components = UarteComponents {
        uart: board.UART0,
        rxd:  board.modem_serial.rxd,
        txd:  board.modem_serial.txd,
        cts:  board.modem_serial.cts,
        rts:  board.modem_serial.rts,
        config: esp_hal::uart::Config::default(),
    };

    let modem_inner = eg915u::spawn_modem!(
        &spawner,
        UarteComponents as uarte_components,
        board.modem_pins,
    );

    Esp32S3Hardware {
        modem:   Esp32S3Modem { inner: modem_inner },
        can_bus: Esp32S3CanBus,
        vcu_io:  Esp32S3VcuIo {
            ignition:       board.ignition_pin,
            immobilize_pin: board.immobilize_pin,
        },
    }
}
