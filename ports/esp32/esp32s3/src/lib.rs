//! # ESP32-S3 Hardware Port (`ports/esp32/esp32s3`)
//!
//! Thin chip-specific crate that wires the shared ESP32 drivers in
//! `ports_esp32_common` to the **roam-edge-xl a4c** PCB.
//!
//! Its only responsibilities are:
//!
//! 1. Implement [`ImmobilizeControl`] for the board crate's `ImmobilizePin`.
//! 2. Define the `Esp32S3Hardware` bundle type alias.
//! 3. Provide `init_hardware` — the single entry point that initialises all
//!    peripherals and returns the ready-to-use hardware bundle.
//!
//! All driver logic (CAN, modem, GNSS, accelerometer, storage, VCU IO) lives
//! in [`ports_esp32_common`] and is shared with the ESP32-C3 port.
//!
//! ## Hardware Resources (roam-edge-xl a4c)
//!
//! | Resource | Peripheral   | Purpose                            |
//! |----------|--------------|------------------------------------|
//! | TIMG0    | TIMG0.timer0 | Embassy time driver + MWDT0        |
//! | TWAI0    | TWAI0        | CAN bus @ 500 kbit/s               |
//! | UART0    | UART0        | EG915U cellular modem (AT commands)|
//! | UART1    | UART1        | LC760z GNSS module (NMEA)          |
//! | I2C0     | I2C0         | LIS2DH12 accelerometer             |
//! | GPIO35   | Input        | Ignition ACC sense                 |
//! | GPIO36   | Output       | Immobilizer relay (active-low)     |
//! | GPIO38   | Input        | LIS2DH12 INT1 interrupt            |
//! | GPIO39/40| TWAI0        | CAN RX / TX                        |
//! | GPIO42/45| UART1        | GNSS TX / RX                       |

#![no_std]
// RPITIT is required by the embassy_executor::task macro and by the
// impl_trait_in_assoc_type usage in ports_esp32_common.
#![feature(impl_trait_in_assoc_type)]

use eg915u::modem::{NetworkModeConfig, RadioAccessTechnology, RegistrationConfig};
use elevate_board_esp::boards::a4c::{Board, ImmobilizePin};
use elevate_firmware_esp::modem::UarteComponents;
use embassy_executor::Spawner;
use esp_hal::peripherals::TIMG0;
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::time::Duration;
use esp_hal::timer::timg::{MwdtStage, TimerGroup, Wdt};
use esp_hal::twai::{BaudRate, TwaiConfiguration, TwaiMode};
use lc760z::Lc760z;
use lis2dh12::asynch::Lis2dh12 as Lis2dh12Driver;
use lis2dh12::{Aoi6d, Mode, Odr, SlaveAddr, FullScale};
use ports_esp32_common::vcu_io::ImmobilizeControl;
use ports_esp32_common::{EspHardware, watchdog_task};

// ─── Re-exports for consumers ─────────────────────────────────────────────────

pub use ports_esp32_common::{
    EspAccel, EspCanBus, EspGnss, EspModem, EspSmsStream, EspStorage, EspVcuIo,
};
pub use ports_esp32_common::watchdog::WATCHDOG_TIMEOUT_SECS;

// ─── Immobilizer relay newtype ────────────────────────────────────────────────

/// Newtype wrapper that bridges [`ImmobilizePin`] (from the board crate) to
/// the [`ImmobilizeControl`] trait (from `ports_esp32_common`).
///
/// A direct `impl ImmobilizeControl for ImmobilizePin` is forbidden by Rust's
/// orphan rule because both types are foreign to this crate. The newtype is a
/// zero-cost abstraction — it compiles away entirely in release builds.
pub struct ImmobilizeRelay(ImmobilizePin);

impl ImmobilizeControl for ImmobilizeRelay {
    fn immobilize(&mut self) {
        self.0.immobilize();
    }

    fn mobilize(&mut self) {
        self.0.mobilize();
    }

    fn is_immobilized(&self) -> bool {
        self.0.is_immobilized()
    }
}

// ─── Hardware Bundle ──────────────────────────────────────────────────────────

/// Concrete hardware bundle for the roam-edge-xl a4c (ESP32-S3) board.
///
/// A type alias over [`EspHardware`] with [`ImmobilizeRelay`] as the relay
/// type. The alias lets `main.rs` use a clear, chip-specific name without
/// dealing with generic parameters.
pub type Esp32S3Hardware = EspHardware<ImmobilizeRelay>;

// ─── Factory ──────────────────────────────────────────────────────────────────

/// Initialise all peripherals for the roam-edge-xl a4c board and return the
/// hardware bundle.
///
/// Called once at the very start of `main`, before any application tasks run.
/// Spawns the watchdog, CAN RX/TX tasks, and modem pump tasks into `spawner`.
pub async fn init_hardware(spawner: Spawner) -> Esp32S3Hardware {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    log_reset_reason();

    let board = Board::build(peripherals);

    // ── Watchdog ────────────────────────────────────────────────────────────
    let timg0 = TimerGroup::new(board.TIMG0);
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
        board.TWAI0,
        board.can_pins.rx,
        board.can_pins.tx,
        BaudRate::B500K,
        TwaiMode::Normal,
    );
    let (can_rx, can_tx) = can_config.into_async().start().split();
    spawner.must_spawn(ports_esp32_common::can::can_rx_task(can_rx));
    spawner.must_spawn(ports_esp32_common::can::can_tx_task(can_tx));

    // ── Cellular modem ──────────────────────────────────────────────────────
    let uarte_components = UarteComponents {
        uart: board.UART0,
        rxd:  board.modem_serial.rxd,
        txd:  board.modem_serial.txd,
        cts:  board.modem_serial.cts,
        rts:  board.modem_serial.rts,
        config: esp_hal::uart::Config::default(),
    };

    let mut modem_inner = eg915u::spawn_modem!(
        &spawner,
        UarteComponents as uarte_components,
        board.modem_pins,
    );

    let (sms_stream, _sms_signal) = modem_inner.get_sms_stream().await;

    let registration_config = RegistrationConfig {
        network_mode: NetworkModeConfig::Automatic {
            priority: RadioAccessTechnology::LTE,
            timeout: embassy_time::Duration::from_secs(8 * 60),
        },
    };
    if let Err(e) = modem_inner.init(registration_config).await {
        defmt::error!("Modem init failed: {:?}", defmt::Debug2Format(&e));
    }

    // ── GNSS ────────────────────────────────────────────────────────────────
    let uart1 = esp_hal::uart::Uart::new(board.UART1, Default::default())
        .expect("UART1 init failed")
        .with_rx(board.gnss_pins.rx)
        .with_tx(board.gnss_pins.tx)
        .into_async();

    let gnss = Lc760z::new(uart1, board.gnss_en, spawner)
        .await
        .expect("LC760z init failed");

    // ── Accelerometer ───────────────────────────────────────────────────────
    let i2c = esp_hal::i2c::master::I2c::new(board.I2C0, esp_hal::i2c::master::Config::default())
        .expect("I2C0 init failed")
        .with_sda(board.i2c_pins.sda)
        .with_scl(board.i2c_pins.scl)
        .into_async();

    // 20 ms delay so the LIS2DH12 completes its power-on sequence before the
    // first I2C transaction. Datasheet specifies 5 ms; 20 ms gives margin for
    // slow power rails.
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
            accel_cfg!(accel.set_mode(Mode::Normal),               "set_mode");
            accel_cfg!(accel.set_odr(Odr::Hz100),                  "set_odr");
            accel_cfg!(accel.set_fs(FullScale::G2),                "set_fs");
            accel_cfg!(accel.set_bdu(true),                        "set_bdu");
            accel_cfg!(accel.enable_axis((true, true, true)),      "enable_axis");
            // High-pass filter on INT1: strips DC gravity so Z-axis at rest
            // doesn't permanently exceed the motion threshold.
            accel_cfg!(accel.enable_hp_filter(false, false, true), "enable_hp_filter");
            // Clear the HP reference register (recommended after enabling HP filter).
            accel_cfg!(accel.get_ref(),                            "get_ref");
            accel_cfg!(accel.enable_lir_int1(true),                "enable_lir_int1");
            accel_cfg!(accel.enable_i1_ia1(true),                  "enable_i1_ia1");
            {
                let mut int1 = accel.int1();
                accel_cfg!(int1.set_mode(Aoi6d::Or),               "int1.set_mode");
                accel_cfg!(int1.enable_high((true, true, true)),    "int1.enable_high");
                accel_cfg!(int1.set_ths(0x10),                     "int1.set_ths");
                accel_cfg!(int1.set_duration(0x00),                "int1.set_duration");
            }
            // Drain any interrupt that fired during configuration so the pin is
            // low when the accel task calls wait_for_high for the first time.
            accel_cfg!(accel.int1().get_src(),                     "int1.get_src (init clear)");
            defmt::info!("LIS2DH12: ready");
            Some(accel)
        }
        Err(_) => {
            // Common causes:
            //   1. Power-on timing — sensor not ready; the 20 ms delay above
            //      usually fixes this. If it persists, check the 3.3 V rail.
            //   2. Wrong I2C address — SA0 HIGH → 0x19 (Alternative(true)).
            //      If SA0 is wired LOW the address is 0x18 (Alternative(false)).
            //   3. I2C bus contention — another device holding SDA/SCL low.
            defmt::error!(
                "LIS2DH12: init failed — accelerometer disabled. \
                Check: 3.3V rail, SA0 pin (HIGH=0x19/LOW=0x18), I2C bus lines."
            );
            None
        }
    };

    Esp32S3Hardware {
        modem:   EspModem::new(modem_inner),
        sms:     EspSmsStream::new(sms_stream),
        can_bus: EspCanBus,
        vcu_io:  EspVcuIo::new(board.ignition_pin, ImmobilizeRelay(board.immobilize_pin)),
        gnss:    EspGnss::new(gnss),
        accel:   EspAccel::new(accel_inner, board.accelerometer_int),
    }
}

// ─── Helpers ──────────────────────────────────────────────────────────────────

fn log_reset_reason() {
    use esp_hal::system::reset_reason;
    let reason = match reset_reason() {
        Some(SocResetReason::ChipPowerOn)    => "Power-on (POR)",
        Some(SocResetReason::CoreSw)         => "Software reset (RTC_CNTL_SW_SYS_RST)",
        Some(SocResetReason::CoreDeepSleep)  => "Deep-sleep wakeup",
        Some(SocResetReason::CoreMwdt0)      => "Watchdog reset — MWDT0 (Timer Group 0)",
        Some(SocResetReason::CoreMwdt1)      => "Watchdog reset — MWDT1 (Timer Group 1)",
        Some(SocResetReason::CoreRtcWdt)     => "Watchdog reset — RTC WDT (digital core)",
        Some(SocResetReason::CpuMwdt0)       => "Watchdog reset — MWDT0 (CPU only)",
        Some(SocResetReason::CpuSw)          => "Software reset (CPU only)",
        Some(SocResetReason::CpuRtcWdt)      => "Watchdog reset — RTC WDT (CPU only)",
        Some(SocResetReason::SysBrownOut)    => "Brown-out reset (VDD unstable)",
        Some(SocResetReason::SysRtcWdt)      => "Watchdog reset — RTC WDT (system + RTC)",
        Some(SocResetReason::CpuMwdt1)       => "Watchdog reset — MWDT1 (CPU only)",
        Some(SocResetReason::SysSuperWdt)    => "Super watchdog reset",
        Some(SocResetReason::SysClkGlitch)   => "Clock glitch reset",
        Some(SocResetReason::CoreEfuseCrc)   => "eFuse CRC error reset",
        Some(SocResetReason::CoreUsbUart)    => "USB-UART reset",
        Some(SocResetReason::CoreUsbJtag)    => "USB-JTAG reset",
        Some(SocResetReason::CorePwrGlitch)  => "Power glitch reset",
        None                                 => "Unknown reset reason",
    };
    defmt::info!("Reset reason: {}", reason);
}
