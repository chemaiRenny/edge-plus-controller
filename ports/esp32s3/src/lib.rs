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
//! | I2C0     | I2C0         | 9     | LIS2DH12 accelerometer           |
//! | GPIO38   | Input        | 9     | LIS2DH12 INT1 interrupt          |

#![no_std]
// RPITIT (`impl Trait` in trait method return positions) and the
// `embassy_executor::task` macro both require this nightly feature.
#![feature(impl_trait_in_assoc_type)]

mod accel;
mod can;
mod gnss;
mod modem;
mod storage;
mod vcu_io;

pub use accel::Esp32S3Accel;
pub use can::Esp32S3CanBus;
pub use gnss::Esp32S3Gnss;
pub use modem::{Esp32S3Modem, Esp32S3SmsStream};
pub use storage::Esp32Storage;
pub use vcu_io::Esp32S3VcuIo;

use can::{can_rx_task, can_tx_task};
use eg915u::modem::{NetworkModeConfig, RadioAccessTechnology, RegistrationConfig};
use elevate_board_esp::boards::a4c::Board;
use elevate_firmware_esp::modem::UarteComponents;
use embassy_executor::Spawner;
use esp_hal::peripherals::TIMG0;
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::time::Duration;
use esp_hal::timer::timg::{MwdtStage, TimerGroup, Wdt};
use esp_hal::twai::{BaudRate, TwaiConfiguration, TwaiMode};
use lc760z::Lc760z;
use lis2dh12::asynch::Lis2dh12 as Lis2dh12Driver;
use lis2dh12::{Aoi6d, Mode, Odr, SlaveAddr};

// ─── Watchdog ─────────────────────────────────────────────────────────────────

/// Hardware watchdog timeout.
///
/// The dedicated [`watchdog_task`] feeds the MWDT0 every 10 seconds.
/// Timeout is 3× the feed interval to allow for scheduling jitter.
const WATCHDOG_TIMEOUT_SECS: u64 = 30;

/// Dedicated background task that feeds the MWDT0 watchdog every 10 seconds.
///
/// Because Embassy uses cooperative scheduling, a deadlocked task (one that
/// never `.await`s) starves the entire executor. The TWDT will fire after
/// [`WATCHDOG_TIMEOUT_SECS`] and reset the chip regardless of which task hung.
#[embassy_executor::task]
async fn watchdog_task(mut wdt: Wdt<TIMG0<'static>>) {
    defmt::info!(
        "Watchdog: started (timeout {}s, feed every 10s)",
        WATCHDOG_TIMEOUT_SECS
    );
    loop {
        wdt.feed();
        embassy_time::Timer::after_secs(10).await;
    }
}

// ─── Hardware Bundle ──────────────────────────────────────────────────────────

/// Owned bundle of all ESP32-S3 hardware drivers.
///
/// Constructed once in `main` by [`init_hardware`] and immediately
/// decomposed into the three domain contexts.
pub struct Esp32S3Hardware {
    pub modem: Esp32S3Modem,
    pub sms: Esp32S3SmsStream,
    pub can_bus: Esp32S3CanBus,
    pub vcu_io: Esp32S3VcuIo,
    pub gnss: Esp32S3Gnss,
    pub accel: Esp32S3Accel,
}

// ─── Factory ──────────────────────────────────────────────────────────────────

fn log_reset_reason() {
    use esp_hal::system::reset_reason;
    let reason = match reset_reason() {
        Some(SocResetReason::ChipPowerOn) => "Power-on (POR)",
        Some(SocResetReason::CoreSw) => "Software reset (RTC_CNTL_SW_SYS_RST)",
        Some(SocResetReason::CoreDeepSleep) => "Deep-sleep wakeup",
        Some(SocResetReason::CoreMwdt0) => "Watchdog reset — MWDT0 (Timer Group 0)",
        Some(SocResetReason::CoreMwdt1) => "Watchdog reset — MWDT1 (Timer Group 1)",
        Some(SocResetReason::CoreRtcWdt) => "Watchdog reset — RTC WDT (digital core)",
        Some(SocResetReason::CpuMwdt0) => "Watchdog reset — MWDT0 (CPU only)",
        Some(SocResetReason::CpuSw) => "Software reset (CPU only)",
        Some(SocResetReason::CpuRtcWdt) => "Watchdog reset — RTC WDT (CPU only)",
        Some(SocResetReason::SysBrownOut) => "Brown-out reset (VDD unstable)",
        Some(SocResetReason::SysRtcWdt) => "Watchdog reset — RTC WDT (system + RTC)",
        Some(SocResetReason::CpuMwdt1) => "Watchdog reset — MWDT1 (CPU only)",
        Some(SocResetReason::SysSuperWdt) => "Super watchdog reset",
        Some(SocResetReason::SysClkGlitch) => "Clock glitch reset",
        Some(SocResetReason::CoreEfuseCrc) => "eFuse CRC error reset",
        Some(SocResetReason::CoreUsbUart) => "USB-UART reset",
        Some(SocResetReason::CoreUsbJtag) => "USB-JTAG reset",
        Some(SocResetReason::CorePwrGlitch) => "Power glitch reset",
        None => "Unknown reset reason",
    };
    defmt::info!("Reset reason: {}", reason);
}

pub async fn init_hardware(spawner: Spawner) -> Esp32S3Hardware {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    log_reset_reason();
    let board = Board::build(peripherals);

    let timg0 = TimerGroup::new(board.TIMG0);
    let mut wdt = timg0.wdt;
    wdt.set_timeout(
        MwdtStage::Stage0,
        Duration::from_secs(WATCHDOG_TIMEOUT_SECS),
    );
    wdt.enable();
    spawner.must_spawn(watchdog_task(wdt));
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
        rxd: board.modem_serial.rxd,
        txd: board.modem_serial.txd,
        cts: board.modem_serial.cts,
        rts: board.modem_serial.rts,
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

    let uart1 = esp_hal::uart::Uart::new(board.UART1, Default::default())
        .expect("UART1 init failed")
        .with_rx(board.gnss_pins.rx)
        .with_tx(board.gnss_pins.tx)
        .into_async();

    let gnss = Lc760z::new(uart1, board.gnss_en, spawner)
        .await
        .expect("LC760z init failed");

    let i2c = esp_hal::i2c::master::I2c::new(board.I2C0, esp_hal::i2c::master::Config::default())
        .expect("I2C0 init failed")
        .with_sda(board.i2c_pins.sda)
        .with_scl(board.i2c_pins.scl)
        .into_async();

    // Small delay so the LIS2DH12 has time to complete its power-on sequence
    // before the first I2C transaction. The datasheet specifies a 5 ms boot
    // time; 20 ms gives margin for slow power rails.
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
            accel_cfg!(accel.set_mode(Mode::Normal), "set_mode");
            accel_cfg!(accel.set_odr(Odr::Hz100), "set_odr");
            accel_cfg!(accel.enable_axis((true, true, true)), "enable_axis");
            accel_cfg!(accel.enable_lir_int1(true), "enable_lir_int1");
            accel_cfg!(accel.enable_i1_ia1(true), "enable_i1_ia1");
            {
                let mut int1 = accel.int1();
                accel_cfg!(int1.set_mode(Aoi6d::Or), "int1.set_mode");
                accel_cfg!(int1.enable_high((true, true, true)), "int1.enable_high");
                accel_cfg!(int1.set_ths(0x10), "int1.set_ths");
                accel_cfg!(int1.set_duration(0x00), "int1.set_duration");
            }
            defmt::info!("LIS2DH12: ready");
            Some(accel)
        }
        Err(_) => {
            // Common causes of init failure:
            //   1. Power-on timing — sensor not ready; the 20 ms delay above
            //      usually fixes this. If it persists, check the 3.3 V rail.
            //   2. Wrong I2C address — SA0 pin HIGH → 0x19 (Alternative(true)).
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
        modem: Esp32S3Modem::new(modem_inner),
        sms: Esp32S3SmsStream::new(sms_stream),
        can_bus: Esp32S3CanBus,
        vcu_io: Esp32S3VcuIo {
            ignition: board.ignition_pin,
            immobilize_pin: board.immobilize_pin,
        },
        gnss: Esp32S3Gnss { inner: gnss },
        accel: Esp32S3Accel {
            inner: accel_inner,
            int_pin: board.accelerometer_int,
        },
    }
}

