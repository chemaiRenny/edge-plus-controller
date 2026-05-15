//! # ESP32-C3 Hardware Port (`ports/esp32/esp32c3`)
//!
//! Thin chip-specific crate that wires the shared ESP32 drivers in
//! `ports_esp32_common` to the **roam-edge C3** PCB.
//!
//! ## Current Status
//!
//! CAN bus, VCU IO, and accelerometer (LIS2DH12) are fully wired and compile
//! today. Three subsystems are **pending** because their upstream crates
//! currently hardcode `esp-hal/esp32s3`:
//!
//! | Subsystem | Blocked by            | Tracking crate                |
//! |-----------|-----------------------|-------------------------------|
//! | Modem     | `elevate-firmware-esp`| `eg915u` transport layer      |
//! | GNSS      | `lc760z`              | `lc760z` (hardcodes S3)       |
//! | Storage   | `elevate-firmware-esp`| `ApplicationStorage`          |
//!
//! When those crates gain C3 support:
//! 1. Add `"dep:lc760z"`, `"dep:elevate-firmware-esp"`, `"dep:eg915u"` to the
//!    `esp32c3` feature in `ports_esp32_common/Cargo.toml`.
//! 2. Remove the `#[cfg(feature = "esp32s3")]` guards in `ports_esp32_common`.
//! 3. Uncomment the modem/GNSS sections in `init_hardware` below.
//! 4. Mirror the full S3 init in `ports/esp32/esp32s3/src/lib.rs`.
//!
//! ## Pin Assignments (PLACEHOLDER — update when C3 schematic is confirmed)
//!
//! All GPIO numbers are placeholders. GPIO 18/19 are USB D−/D+ on ESP32-C3.
//!
//! | Resource         | GPIO (placeholder) | Purpose                        |
//! |------------------|--------------------|--------------------------------|
//! | TIMG0            | TIMG0.timer0       | Embassy time driver + MWDT0   |
//! | TWAI0            | TWAI0              | CAN bus @ 500 kbit/s          |
//! | GPIO 4           | TWAI TX            | CAN TX                        |
//! | GPIO 5           | TWAI RX            | CAN RX                        |
//! | I2C0             | I2C0               | LIS2DH12 accelerometer        |
//! | GPIO 2/3         | I2C0 SCL/SDA       | Accelerometer I2C             |
//! | GPIO 1           | Input              | LIS2DH12 INT1 interrupt       |
//! | GPIO 0           | Input              | Ignition ACC sense            |
//! | GPIO 21          | Output             | Immobilizer relay (active-low)|

#![no_std]
#![feature(impl_trait_in_assoc_type)]

use bsp::comms::{CellularModem, NullTcpStream, SimStatus};
use bsp::storage::AppStorage;
use embassy_executor::Spawner;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::peripherals::TIMG0;
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::time::Duration;
use esp_hal::timer::timg::{MwdtStage, TimerGroup, Wdt};
use esp_hal::twai::{BaudRate, TwaiConfiguration, TwaiMode};
use lis2dh12::asynch::Lis2dh12 as Lis2dh12Driver;
use lis2dh12::{Aoi6d, Mode, Odr, SlaveAddr};
use ports_esp32_common::vcu_io::ImmobilizeControl;
use ports_esp32_common::{EspHardware, watchdog_task};

// ─── Re-exports for consumers ─────────────────────────────────────────────────

pub use bsp::comms::NullSmsStream;
pub use bsp::gnss::NullGnss;
pub use ports_esp32_common::{EspAccel, EspCanBus, EspVcuIo};
pub use ports_esp32_common::watchdog::WATCHDOG_TIMEOUT_SECS;

// ─── Immobilizer relay ────────────────────────────────────────────────────────

/// Active-low relay driver for the C3 immobilizer output.
///
/// Wraps `Output<'static>` directly because there is no C3 board crate yet.
/// When `elevate-board-esp` gains a C3 board entry, replace this with the
/// newtype-over-`ImmobilizePin` pattern used in the S3 port.
pub struct ImmobilizeRelay(Output<'static>);

impl ImmobilizeControl for ImmobilizeRelay {
    fn immobilize(&mut self) {
        self.0.set_low();
    }

    fn mobilize(&mut self) {
        self.0.set_high();
    }

    fn is_immobilized(&self) -> bool {
        self.0.is_set_low()
    }
}

// ─── Null modem (no cellular on C3 yet) ──────────────────────────────────────

/// Stub modem for the C3 board.
///
/// The EG915U modem driver (`elevate-firmware-esp`) currently hardcodes
/// `esp-hal/esp32s3`. Until that crate gains C3 support, all modem operations
/// return `Err(())` so the telemetry publisher backs off without exercising
/// any hardware.
pub struct Esp32C3Modem;

impl CellularModem for Esp32C3Modem {
    type Error = ();
    type TcpStream = NullTcpStream;

    async fn activate(&mut self) -> Result<(), ()> { Err(()) }
    async fn deactivate(&mut self) -> Result<(), ()> { Ok(()) }
    async fn reset(&mut self) -> Result<(), ()> { Ok(()) }
    fn set_apn(&mut self, _apn: &str) {}
    async fn wait_for_registration(&mut self) -> Result<(), ()> { Err(()) }
    async fn send_sms(&mut self, _number: &str, _message: &str) -> Result<(), ()> { Err(()) }
    async fn check_sim_status(&mut self) -> Result<SimStatus, ()> { Err(()) }
    async fn connect_tcp(&mut self, _host: &str, _port: u16) -> Result<NullTcpStream, ()> { Err(()) }
    async fn get_timestamp(&mut self) -> Result<i64, ()> { Err(()) }
}

// ─── Null storage (no flash driver on C3 yet) ─────────────────────────────────

/// No-op storage for the C3 board.
///
/// `elevate-firmware-esp` (which provides `ApplicationStorage`) currently
/// hardcodes `esp-hal/esp32s3`. Until it gains C3 support, reads return
/// `T::default()` and writes are discarded.
pub struct Esp32C3Storage<T: Default>(core::marker::PhantomData<T>);

impl<T: Default> Default for Esp32C3Storage<T> {
    fn default() -> Self {
        Self(core::marker::PhantomData)
    }
}

impl<T: Default> AppStorage<T> for Esp32C3Storage<T> {
    type Error = ();

    fn read_application_data(&mut self) -> Result<T, ()> {
        Ok(T::default())
    }

    fn write_application_data(&mut self, _data: &T) -> Result<(), ()> {
        Ok(())
    }
}

// ─── Hardware Bundle ──────────────────────────────────────────────────────────

/// Concrete hardware bundle for the roam-edge C3 board.
pub type Esp32C3Hardware = EspHardware<ImmobilizeRelay>;

// ─── Factory ──────────────────────────────────────────────────────────────────

/// Initialise all peripherals for the roam-edge C3 board and return the
/// hardware bundle.
///
/// # Pin assignments
///
/// All GPIO numbers are placeholders — update when the C3 schematic is
/// confirmed. Search `TODO: C3` in this file to find every pin.
pub async fn init_hardware(spawner: Spawner) -> Esp32C3Hardware {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    log_reset_reason();

    // ── Pin assignments ─────────────────────────────────────────────────────
    // TODO: C3 — replace every GPIO number with the value from the schematic.

    // CAN bus (TWAI0)
    let can_rx_pin = peripherals.GPIO5;   // TODO: C3 CAN RX
    let can_tx_pin = peripherals.GPIO4;   // TODO: C3 CAN TX

    // Accelerometer (I2C0)
    let i2c_sda   = peripherals.GPIO3;                                 // TODO: C3 I2C SDA
    let i2c_scl   = peripherals.GPIO2;                                 // TODO: C3 I2C SCL
    let accel_int = Input::new(peripherals.GPIO1, InputConfig::default());         // TODO: C3 LIS2DH12 INT1

    // VCU IO
    let ignition_pin   = Input::new(peripherals.GPIO0, InputConfig::default());    // TODO: C3 IGN ACC
    let immobilize_pin = Output::new(peripherals.GPIO21, Level::High, OutputConfig::default()); // TODO: C3 relay (active-low)

    // ── Watchdog ────────────────────────────────────────────────────────────
    let timg0 = TimerGroup::new(peripherals.TIMG0);
    let mut wdt: Wdt<TIMG0> = timg0.wdt;
    wdt.set_timeout(
        MwdtStage::Stage0,
        Duration::from_secs(WATCHDOG_TIMEOUT_SECS),
    );
    wdt.enable();
    spawner.must_spawn(watchdog_task(wdt));
    esp_hal_embassy::init(timg0.timer0);

    // ── CAN bus ─────────────────────────────────────────────────────────────
    let can_config = TwaiConfiguration::new(
        peripherals.TWAI0,
        can_rx_pin,
        can_tx_pin,
        BaudRate::B500K,
        TwaiMode::Normal,
    );
    let (can_rx, can_tx) = can_config.into_async().start().split();
    spawner.must_spawn(ports_esp32_common::can::can_rx_task(can_rx));
    spawner.must_spawn(ports_esp32_common::can::can_tx_task(can_tx));

    // ── GNSS ────────────────────────────────────────────────────────────────
    // TODO: Uncomment when lc760z gains C3 support (removes esp-hal/esp32s3 dep).
    // let uart1 = esp_hal::uart::Uart::new(peripherals.UART1, Default::default())
    //     .expect("UART1 init failed")
    //     .with_rx(peripherals.GPIO15)  // TODO: C3 GNSS RX
    //     .with_tx(peripherals.GPIO16)  // TODO: C3 GNSS TX
    //     .into_async();
    // let gnss_en = Output::new(peripherals.GPIO17, Level::High, OutputConfig::default()); // TODO: C3 GNSS EN
    // let gnss = Lc760z::new(uart1, gnss_en, spawner).await.expect("LC760z init failed");

    // ── Accelerometer ───────────────────────────────────────────────────────
    let i2c = esp_hal::i2c::master::I2c::new(peripherals.I2C0, esp_hal::i2c::master::Config::default())
        .expect("I2C0 init failed")
        .with_sda(i2c_sda)
        .with_scl(i2c_scl)
        .into_async();

    embassy_time::Timer::after_millis(20).await;

    let accel_inner = match Lis2dh12Driver::new(i2c, SlaveAddr::Alternative(true)).await {
        Ok(mut accel) => {
            defmt::info!("LIS2DH12: detected OK, configuring...");
            macro_rules! accel_cfg {
                ($expr:expr, $name:literal) => {
                    if $expr.await.is_err() {
                        defmt::error!("LIS2DH12: config step '{}' failed", $name);
                    }
                };
            }
            accel_cfg!(accel.set_mode(Mode::Normal),           "set_mode");
            accel_cfg!(accel.set_odr(Odr::Hz100),              "set_odr");
            accel_cfg!(accel.enable_axis((true, true, true)),  "enable_axis");
            accel_cfg!(accel.enable_lir_int1(true),            "enable_lir_int1");
            accel_cfg!(accel.enable_i1_ia1(true),              "enable_i1_ia1");
            {
                let mut int1 = accel.int1();
                accel_cfg!(int1.set_mode(Aoi6d::Or),            "int1.set_mode");
                accel_cfg!(int1.enable_high((true, true, true)), "int1.enable_high");
                accel_cfg!(int1.set_ths(0x10),                  "int1.set_ths");
                accel_cfg!(int1.set_duration(0x00),             "int1.set_duration");
            }
            defmt::info!("LIS2DH12: ready");
            Some(accel)
        }
        Err(_) => {
            defmt::error!(
                "LIS2DH12: init failed — accelerometer disabled. \
                Check: 3.3V rail, SA0 pin (HIGH=0x19/LOW=0x18), I2C bus lines."
            );
            None
        }
    };

    // ── Modem ───────────────────────────────────────────────────────────────
    // TODO: Uncomment when elevate-firmware-esp gains C3 support. See module
    // doc for the full steps. Mirror the S3 pattern in esp32s3/src/lib.rs.

    Esp32C3Hardware {
        can_bus: EspCanBus,
        vcu_io:  EspVcuIo::new(ignition_pin, ImmobilizeRelay(immobilize_pin)),
        accel:   EspAccel::new(accel_inner, accel_int),
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn log_reset_reason() {
    use esp_hal::system::reset_reason;
    match reset_reason() {
        Some(SocResetReason::ChipPowerOn)   => defmt::info!("Reset reason: Power-on (POR)"),
        Some(SocResetReason::CoreSw)        => defmt::info!("Reset reason: Software reset"),
        Some(SocResetReason::CoreDeepSleep) => defmt::info!("Reset reason: Deep-sleep wakeup"),
        Some(SocResetReason::CoreMwdt0)     => defmt::info!("Reset reason: Watchdog — MWDT0"),
        Some(SocResetReason::CoreRtcWdt)    => defmt::info!("Reset reason: Watchdog — RTC WDT"),
        Some(SocResetReason::SysBrownOut)   => defmt::info!("Reset reason: Brown-out reset"),
        Some(r) => defmt::info!("Reset reason: {:?}", defmt::Debug2Format(&r)),
        None    => defmt::info!("Reset reason: unknown"),
    }
}
