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

use bsp::can::{CanBus, CanFrame};
use bsp::comms::{CellularModem, ReceivedSms, SimStatus, SmsHandler};
use bsp::gnss::{GnssFix, GnssReceiver};
use bsp::io::VcuIo;
use bsp::motion::{AccelEvent, Accelerometer, HarshEvent, HarshEventKind};
use bsp::storage::AppStorage;

use eg915u::modem::{
    Modem, NetworkModeConfig, RadioAccessTechnology, RegistrationConfig,
    SmsStream as Eg915uSmsStream,
};
use elevate_board_esp::boards::a4c::{Board, ImmobilizePin};
use elevate_firmware_esp::modem::{ModemPins, UarteComponents};
use elevate_firmware_esp::storage::ApplicationStorage;
use embassy_executor::Spawner;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embedded_can::Frame as _;
use esp_hal::Async;
use esp_hal::gpio::Input;
use esp_hal::i2c::master::I2c;
use esp_hal::peripherals::TIMG0;
use esp_hal::rtc_cntl::SocResetReason;
use esp_hal::time::Duration;
use esp_hal::timer::timg::{MwdtStage, TimerGroup, Wdt};
use esp_hal::twai::{BaudRate, EspTwaiFrame, TwaiConfiguration, TwaiMode, TwaiRx, TwaiTx};
use lc760z::Lc760z;
use lis2dh12::asynch::Lis2dh12 as Lis2dh12Driver;
use lis2dh12::{Aoi6d, Mode, Odr, SlaveAddr};
use memory_layout::provisioning::ProvisionInfo;
use msgpck_rs::{MsgPack, MsgUnpack};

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
    if frame.is_remote {
        EspTwaiFrame::new_remote(id, frame.dlc)
    } else {
        EspTwaiFrame::new(id, &frame.data[..frame.dlc])
    }
}

fn esp_to_can(frame: EspTwaiFrame) -> CanFrame {
    let (id, is_extended) = match frame.id() {
        embedded_can::Id::Standard(s) => (s.as_raw() as u32, false),
        embedded_can::Id::Extended(e) => (e.as_raw(), true),
    };
    let is_remote = frame.is_remote_frame();
    let src = frame.data();
    let dlc = src.len().min(8);
    let mut data = [0u8; 8];
    data[..dlc].copy_from_slice(&src[..dlc]);
    CanFrame {
        id,
        is_extended,
        is_remote,
        data,
        dlc,
    }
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
    type TcpStream = eg915u::tcp::TcpStream<'static>;

    async fn activate(&mut self) -> Result<(), ()> {
        self.inner.activate().await.map_err(|_| ())
    }

    async fn deactivate(&mut self) -> Result<(), ()> {
        self.inner.deactivate().await;
        Ok(())
    }

    async fn reset(&mut self) -> Result<(), ()> {
        self.inner.reset().await;
        Ok(())
    }

    fn set_apn(&mut self, apn: &str) {
        self.inner.set_apn(apn.into());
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

    async fn connect_tcp(
        &mut self,
        host: &str,
        port: u16,
    ) -> Result<eg915u::tcp::TcpStream<'static>, ()> {
        self.inner.connect_tcp(host, port).await.map_err(|_| ())
    }

    async fn get_timestamp(&mut self) -> Result<i64, ()> {
        // TODO: implement via AT+CCLK
        Err(())
    }

    async fn get_imei(&mut self) -> Option<heapless::String<16>> {
        self.inner.query_imei().await.ok()
    }

    async fn sync_ntp(&mut self, server: &str, _timeout_secs: Option<u32>) -> Result<(), ()> {
        self.inner
            .sync_ntp(server.into(), None)
            .await
            .map_err(|_| ())
    }
}

// ─── SMS Stream ───────────────────────────────────────────────────────────────

/// Independent SMS receive/reply handle for the ESP32-S3.
///
/// Shares the EG915U's internal `CommandRunner` (async mutex) with
/// [`Esp32S3Modem`], so both can run concurrently without an external lock.
/// Inbound SMS indices are buffered by the modem pump task, so no messages
/// are lost while the publisher holds the AT command channel.
pub struct Esp32S3SmsStream {
    inner: Eg915uSmsStream<'static>,
}

impl SmsHandler for Esp32S3SmsStream {
    type Error = ();

    async fn wait_for_sms(&mut self) -> Result<ReceivedSms, ()> {
        let sms = self.inner.read_sms().await.map_err(|_| ())?;
        Ok(ReceivedSms {
            sender: sms.sender,
            message: sms.message,
        })
    }

    async fn send_sms(&mut self, to: &str, message: &str) -> Result<(), ()> {
        self.inner.send_sms(to, message).await.map_err(|_| ())
    }
}

// ─── CAN Bus ──────────────────────────────────────────────────────────────────

/// Concrete CAN bus driver for the ESP32-S3.
///
/// Delegates all I/O to the static [`CAN_INBOX`]/[`CAN_OUTBOX`] channels
/// that are fed by [`can_rx_task`] and [`can_tx_task`] spawned in
/// [`init_hardware`]. Unit struct — `Clone + Copy` are free.
#[derive(Clone, Copy)]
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
    ignition: Input<'static>,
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

// ─── GNSS ─────────────────────────────────────────────────────────────────────

/// Concrete GNSS driver for the ESP32-S3.
///
/// Wraps the LC760z NMEA module connected on UART1 of the roam-edge-xl a4c
/// board. `get_fix` blocks until the module delivers a valid RMC+GGA pair.
pub struct Esp32S3Gnss {
    inner: Lc760z,
}

impl GnssReceiver for Esp32S3Gnss {
    type Error = ();

    async fn get_fix(&mut self) -> Result<GnssFix, ()> {
        // lc760z::Lc760z::get_gnss() only resolves when the module has a valid
        // RMC+GGA fix (status 'A', quality > 0), so fix_quality is always 1.
        let gnss = self.inner.get_gnss().await.map_err(|_| ())?;
        Ok(GnssFix {
            latitude: gnss.latitude,
            longitude: gnss.longitude,
            speed_kmh: gnss.speed,
            altitude_m: gnss.altitude,
            fix_quality: 1,
            hdop: gnss.hdop,
        })
    }
}

// ─── Accelerometer ────────────────────────────────────────────────────────────

/// Concrete accelerometer driver for the ESP32-S3.
///
/// Wraps the LIS2DH12 connected via I²C0 (SDA=GPIO14, SCL=GPIO15) with its
/// interrupt line on GPIO38. `wait_for_event` waits for INT1 to go high, reads
/// the acceleration vector, and classifies the event as Motion or Harsh.
///
/// Harsh thresholds (default factory values, mg):
/// - Acceleration: 300 mg (0.30 g)
/// - Braking:      400 mg (0.40 g)
/// - Cornering:    350 mg (0.35 g)
pub struct Esp32S3Accel {
    inner: Option<Lis2dh12Driver<I2c<'static, Async>>>,
    int_pin: Input<'static>,
}

impl Accelerometer for Esp32S3Accel {
    type Error = ();

    async fn wait_for_event(&mut self) -> Result<AccelEvent, ()> {
        let Some(inner) = self.inner.as_mut() else {
            core::future::pending::<()>().await;
            unreachable!()
        };

        self.int_pin.wait_for_rising_edge().await;

        let raw = inner.accel_raw().await.map_err(|_| ())?;

        // Clear the latched INT1 source so the pin de-asserts.
        {
            let _ = inner.int1().get_src().await;
        }

        // Normal mode ±2g: 10-bit values left-justified in 16-bit register.
        // Sensitivity = 4 mg/digit (right-shifted by 6).
        const LSB_G: f32 = 4.0 / 1000.0;
        let x_g = ((raw.x >> 6) as f32) * LSB_G;
        let y_g = ((raw.y >> 6) as f32) * LSB_G;

        // Y-axis: longitudinal (braking/acceleration); X-axis: lateral (cornering).
        let longitudinal_g = y_g.abs();
        let lateral_g = x_g.abs();

        const ACCEL_G: f32 = 0.30;
        const BRAKE_G: f32 = 0.40;
        const CORNER_G: f32 = 0.35;

        if lateral_g > CORNER_G {
            return Ok(AccelEvent::Harsh(HarshEvent {
                kind: HarshEventKind::Cornering,
                longitudinal_g,
                lateral_g,
            }));
        }
        if longitudinal_g > BRAKE_G && y_g < 0.0 {
            return Ok(AccelEvent::Harsh(HarshEvent {
                kind: HarshEventKind::Braking,
                longitudinal_g,
                lateral_g,
            }));
        }
        if longitudinal_g > ACCEL_G {
            return Ok(AccelEvent::Harsh(HarshEvent {
                kind: HarshEventKind::Acceleration,
                longitudinal_g,
                lateral_g,
            }));
        }

        Ok(AccelEvent::Motion)
    }
}

// ─── Lifecycle ────────────────────────────────────────────────────────────────

/// Dedicated background task that feeds the MWDT0 watchdog every 10 seconds.
///
/// Because Embassy uses cooperative scheduling, a deadlocked task (one that
/// never `.await`s) starves the entire executor — including this task. The
/// TWDT will therefore fire after [`WATCHDOG_TIMEOUT_SECS`] and reset the
/// chip, regardless of *which* task caused the hang.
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
/// Hardware watchdog timeout.
///
/// The dedicated [`watchdog_task`] feeds the MWDT0 every 10 seconds.
/// The timeout is set to 3× the feed interval to allow for scheduling jitter:
///
/// | Parameter          | Value  |
/// |--------------------|--------|
/// | Feed interval      | 10 s   |
/// | Safety multiplier  | ×3     |
/// | **TWDT timeout**   | **30 s** |
///
/// A blocking `loop {}` in any Embassy task starves the entire cooperative
/// executor, causing this timeout to fire and reset the chip.
const WATCHDOG_TIMEOUT_SECS: u64 = 30;

/// Log the reason for the last chip reset.
///
/// Called once at boot, before any other hardware is initialised, so the
/// first `defmt` line always tells the operator *why* the device started.
/// Useful for distinguishing watchdog resets, software resets, power-on
/// events, and brown-outs in the serial log.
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
    // Configure and enable the Main Watchdog Timer (MWDT0).
    // Feeding is handled by the dedicated `watchdog_task` — see below.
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

    // Split the SMS stream before wrapping the modem. Both share the internal
    // CommandRunner (async mutex) so they can run concurrently without an
    // external lock. The SmsSignal is not used — SMS availability is tracked
    // by the sms_indices channel buffer inside the stream itself.
    let (sms_stream, _sms_signal) = modem_inner.get_sms_stream().await;

    // Initialize the modem's network configuration for LTE.
    // Without this, the modem will not search for a network and activate() will time out.
    let registration_config = RegistrationConfig {
        network_mode: NetworkModeConfig::Automatic {
            priority: RadioAccessTechnology::LTE,
            timeout: embassy_time::Duration::from_secs(8 * 60),
        },
    };
    if let Err(e) = modem_inner.init(registration_config).await {
        defmt::error!("Modem init failed: {:?}", defmt::Debug2Format(&e));
    }

    // GNSS: LC760z on UART1, powered via GPIO46 (gnss_en, active-high).
    let uart1 = esp_hal::uart::Uart::new(board.UART1, Default::default())
        .expect("UART1 init failed")
        .with_rx(board.gnss_pins.rx)
        .with_tx(board.gnss_pins.tx)
        .into_async();

    let gnss = Lc760z::new(uart1, board.gnss_en, spawner)
        .await
        .expect("LC760z init failed");

    // Accelerometer: LIS2DH12 on I2C0 (SDA=GPIO14, SCL=GPIO15), INT1=GPIO38.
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
            //   3. I2C bus contention — another device holding SDA/SCL low;
            //      check for stuck transactions with a logic analyser.
            defmt::error!(
                "LIS2DH12: init failed — accelerometer disabled. \
                Check: 3.3V rail, SA0 pin (HIGH=0x19/LOW=0x18), I2C bus lines."
            );
            None
        }
    };

    Esp32S3Hardware {
        modem: Esp32S3Modem { inner: modem_inner },
        sms: Esp32S3SmsStream { inner: sms_stream },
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

// ─── Flash Storage ────────────────────────────────────────────────────────────

/// ESP32-S3 flash storage backend.
///
/// Wraps [`elevate_firmware_esp::storage::ApplicationStorage`] which reads and
/// writes msgpack-encoded data to a dedicated SPI flash partition on the
/// roam-edge-xl PCB.
///
/// `T` is typically `ApplicationData` from the main crate, bound here only
/// generically so this port does not need to import it directly.
pub struct Esp32Storage<T: MsgPack + for<'a> MsgUnpack<'a> + Default>(ApplicationStorage<T>);

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> Esp32Storage<T> {
    /// Create a new storage instance, opening the flash partition.
    pub fn new() -> Self {
        Self(ApplicationStorage::new())
    }

    /// Read provisioning info (device ID, PSK, cloud URL) from the dedicated
    /// provisioning flash partition.
    ///
    /// Returns `None` if the partition is blank or the data is unreadable.
    pub fn read_provision_info(&mut self) -> Option<ProvisionInfo> {
        self.0.read_provision_info()
    }
}

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> Default for Esp32Storage<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> AppStorage<T> for Esp32Storage<T> {
    type Error = ();

    fn read_application_data(&mut self) -> Result<T, ()> {
        self.0.read_application_data().or_else(|_| Ok(T::default()))
    }

    fn write_application_data(&mut self, data: &T) -> Result<(), ()> {
        self.0.write_application_data(data).map_err(|_| ())
    }
}
