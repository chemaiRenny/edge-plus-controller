//! # Edge Plus Controller — Entry Point
//!
//! This is the top-level bootstrapper for the unified MCU/VCU firmware.
//! Its only jobs are to:
//!
//! 1. Select the hardware port via Cargo feature flags.
//! 2. Initialise the port's hardware peripherals.
//! 3. Decompose those peripherals into typed domain contexts.
//! 4. Hand the contexts to [`start_business_logic`] and never return.
//!
//! All business logic lives in `src/telemetry/` and `src/control/`.
//! All hardware bindings live in `ports/`.
//!
//! ## Feature Flags
//!
//! | Feature          | Target                        | Use-case                              |
//! |------------------|-------------------------------|---------------------------------------|
//! | `port-esp32s3`   | ESP32-S3 (no_std, Xtensa)     | Production hardware (unified MCU+VCU) |
//! | `port-esp32c3`   | ESP32-C3 (no_std, RISC-V)     | C3 variant — stub until board crate ready |
//! | `port-stm32f105rb` | STM32F105RB (no_std)        | VCU-only board (control, no modem)    |
//! | `port-sim`       | Linux (std)                   | Development, CI, host-based tests     |
//!
//! Exactly **one** port feature must be active per build.

#![cfg_attr(not(feature = "port-sim"), no_std)]
#![cfg_attr(not(feature = "port-sim"), no_main)]
#![feature(impl_trait_in_assoc_type)]

#[cfg(feature = "port-stm32f105rb")]
use defmt_rtt as _;

// panic_probe provides the panic handler for STM32 builds.
#[cfg(feature = "port-stm32f105rb")]
use panic_probe as _;

#[cfg(any(feature = "port-esp32s3", feature = "port-esp32c3"))]
use esp_backtrace as _;
#[cfg(any(feature = "port-esp32s3", feature = "port-esp32c3"))]
use esp_println as _;

pub mod app_context;
pub mod application_data;
pub mod control;
pub mod telemetry;

use app_context::AppContext;
use application_data::{ApplicationData, SharedVehicleState};
use bsp::can::CanBus;
use bsp::comms::{CellularModem, SmsHandler};
use bsp::gnss::GnssReceiver;
use bsp::io::VcuIo;
use bsp::motion::Accelerometer;
use bsp::storage::AppStorage;
use control::control_context::ControlContext;
use embassy_futures::join::{join, join5};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::pubsub::PubSubChannel;
use static_cell::StaticCell;
use telemetry::telemetry_context::TelemetryContext;

// ─── Shared State Channel ─────────────────────────────────────────────────────

const STATE_CHANNEL_CAP: usize = 1;
const STATE_CHANNEL_SUBS: usize = 1;
const STATE_CHANNEL_PUBS: usize = 1;

static STATE_CHANNEL: StaticCell<
    PubSubChannel<
        CriticalSectionRawMutex,
        SharedVehicleState,
        STATE_CHANNEL_CAP,
        STATE_CHANNEL_SUBS,
        STATE_CHANNEL_PUBS,
    >,
> = StaticCell::new();

// ─── ESP32-S3 Entry Point ─────────────────────────────────────────────────────

#[cfg(feature = "port-esp32s3")]
use esp_hal_embassy::main as embassy_main;

// App descriptor required by the ESP-IDF bootloader to validate the binary.
// #[used] forces the linker to retain ESP_APP_DESC even with LTO active.
#[cfg(feature = "port-esp32s3")]
esp_bootloader_esp_idf::esp_app_desc!();

#[cfg(feature = "port-esp32s3")]
#[used]
static _APP_DESC_ANCHOR: &esp_bootloader_esp_idf::EspAppDesc = &ESP_APP_DESC;

#[cfg(feature = "port-esp32s3")]
#[embassy_main]
async fn main(spawner: embassy_executor::Spawner) {
    print_banner();
    let hw = ports_esp32s3::init_hardware(spawner).await;

    let telemetry_ctx = TelemetryContext::new(hw.modem, heapless::String::new());
    let control_ctx = ControlContext::new(hw.can_bus, hw.vcu_io);

    let mut storage = ports_esp32s3::EspStorage::<ApplicationData>::new();
    let mut provisioning_info = storage.read_provision_info();

    match &provisioning_info {
        Some(p) => defmt::info!(
            "Provisioning: device_id={} url={}",
            p.device_id,
            p.url.as_str()
        ),
        None => defmt::warn!("Provisioning: no provisioning info found"),
    }

    // Phase 7: initialise the OTA handler, determine the active firmware bank,
    // and mark the current boot as successful so the bootloader won't roll back.
    let mut ota = elevate_firmware_esp::ota::OtaHandler::new()
        .await
        .expect("OTA handler init failed");

    let active_bank = match ota.current_bank() {
        elevate_firmware_esp::ota::Bank::Bank0 => {
            elevate_characteristics::core::ApplicationBank::Bank0
        }
        elevate_firmware_esp::ota::Bank::Bank1 => {
            elevate_characteristics::core::ApplicationBank::Bank1
        }
        elevate_firmware_esp::ota::Bank::Unknown => {
            defmt::warn!("OTA: unknown boot bank — assuming Bank0");
            elevate_characteristics::core::ApplicationBank::Bank0
        }
    };

    ota.mark_boot_successful()
        .expect("OTA: failed to mark boot successful");

    let ota_storage = elevate_firmware_esp::storage::ApplicationStorage::<ApplicationData>::new();

    let app_ctx =
        AppContext::new(storage, active_bank, provisioning_info).with_ota(ota, ota_storage);

    start_business_logic(
        telemetry_ctx,
        control_ctx,
        app_ctx,
        hw.gnss,
        hw.accel,
        hw.sms,
    )
    .await;
}

// ─── ESP32-C3 Entry Point ─────────────────────────────────────────────────────

#[cfg(feature = "port-esp32c3")]
use esp_hal_embassy::main as embassy_main_c3;

#[cfg(feature = "port-esp32c3")]
esp_bootloader_esp_idf::esp_app_desc!();

#[cfg(feature = "port-esp32c3")]
#[used]
static _APP_DESC_ANCHOR_C3: &esp_bootloader_esp_idf::EspAppDesc = &ESP_APP_DESC;

#[cfg(feature = "port-esp32c3")]
#[embassy_main_c3]
async fn main(spawner: embassy_executor::Spawner) {
    print_banner();
    let hw = ports_esp32c3::init_hardware(spawner).await;

    let telemetry_ctx = TelemetryContext::new(hw.modem, heapless::String::new());
    let control_ctx = ControlContext::new(hw.can_bus, hw.vcu_io);

    let mut storage = ports_esp32c3::EspStorage::<ApplicationData>::new();
    let provisioning_info = storage.read_provision_info();

    match &provisioning_info {
        Some(p) => defmt::info!(
            "Provisioning: device_id={} url={}",
            p.device_id,
            p.url.as_str()
        ),
        None => defmt::warn!("Provisioning: no provisioning info found"),
    }

    let mut ota = elevate_firmware_esp::ota::OtaHandler::new()
        .await
        .expect("OTA handler init failed");

    let active_bank = match ota.current_bank() {
        elevate_firmware_esp::ota::Bank::Bank0 => {
            elevate_characteristics::core::ApplicationBank::Bank0
        }
        elevate_firmware_esp::ota::Bank::Bank1 => {
            elevate_characteristics::core::ApplicationBank::Bank1
        }
        elevate_firmware_esp::ota::Bank::Unknown => {
            defmt::warn!("OTA: unknown boot bank — assuming Bank0");
            elevate_characteristics::core::ApplicationBank::Bank0
        }
    };

    ota.mark_boot_successful()
        .expect("OTA: failed to mark boot successful");

    let ota_storage = elevate_firmware_esp::storage::ApplicationStorage::<ApplicationData>::new();

    let app_ctx =
        AppContext::new(storage, active_bank, provisioning_info).with_ota(ota, ota_storage);

    start_business_logic(
        telemetry_ctx,
        control_ctx,
        app_ctx,
        hw.gnss,
        hw.accel,
        hw.sms,
    )
    .await;
}

// ─── STM32F105RB (VCU board) Entry Point ──────────────────────────────────────

/// Entry point for the STM32F105RB build.
///
/// No modem: `Stm32F105Modem` always returns `Err`, so the publisher loop
/// backs off indefinitely. The VCU service runs and keeps CAN + GPIO active.
#[cfg(feature = "port-stm32f105rb")]
#[embassy_executor::main]
async fn main(spawner: embassy_executor::Spawner) {
    print_banner();
    let hw = ports_stm32f105rb::init_hardware(spawner);

    let telemetry_ctx = TelemetryContext::new(hw.modem, heapless::String::new());
    let control_ctx = ControlContext::new(hw.can_bus, hw.gpio);

    let storage: ports_stm32f105rb::Stm32F105Storage<ApplicationData> = Default::default();
    let app_ctx = AppContext::new(
        storage,
        elevate_characteristics::core::ApplicationBank::Bank0,
        None,
    );

    start_business_logic(
        telemetry_ctx,
        control_ctx,
        app_ctx,
        hw.gnss,
        hw.accel,
        hw.sms,
    )
    .await;
}

// ─── Linux Simulation Entry Point ─────────────────────────────────────────────

/// Entry point for the Linux simulation build.
#[cfg(feature = "port-sim")]
#[embassy_executor::main]
async fn main(_spawner: embassy_executor::Spawner) {
    print_banner();
    let hw = ports_sim::init_hardware();

    let telemetry_ctx = TelemetryContext::new(hw.modem, heapless::String::new());
    let control_ctx = ControlContext::new(hw.can_bus, hw.vcu_io);

    let storage: ports_sim::SimStorage<ApplicationData> = Default::default();
    let app_ctx = AppContext::new(
        storage,
        elevate_characteristics::core::ApplicationBank::Bank0,
        None,
    );

    start_business_logic(
        telemetry_ctx,
        control_ctx,
        app_ctx,
        hw.gnss,
        hw.accel,
        hw.sms,
    )
    .await;
}

// ─── Core Business Logic ──────────────────────────────────────────────────────

/// Start all application services concurrently and run forever.
///
/// This is the single hand-off point between the port (hardware) layer and the
/// application (business logic) layer. It owns all three domain contexts for its
/// entire lifetime.
///
/// # Concurrency Model
///
/// `embassy_futures::join` keeps everything in one statically-dispatched task.
/// Embassy tasks do not support generic type parameters; `join` avoids the
/// limitation while retaining zero dynamic dispatch (`dyn Trait`).
///
/// # Type Parameters
///
/// | Param | Bound               | Description              |
/// |-------|---------------------|--------------------------|
/// | `M`   | [`CellularModem`]   | Cellular network driver  |
/// | `C`   | [`CanBus`]          | CAN bus driver           |
/// | `I`   | [`VcuIo`]           | VCU GPIO driver          |
/// | `S`   | [`AppStorage`]      | Flash storage driver     |
/// | `G`   | [`GnssReceiver`]    | GNSS receiver driver     |
/// | `A`   | [`Accelerometer`]   | Accelerometer driver     |
/// | `H`   | [`SmsHandler`]      | Inbound SMS handler      |
pub async fn start_business_logic<M, C, I, S, G, A, H>(
    telemetry_ctx: TelemetryContext<M>,
    control_ctx: ControlContext<C, I>,
    mut app_ctx: AppContext<S>,
    gnss: G,
    accel: A,
    sms: H,
) where
    M: CellularModem + 'static,
    C: CanBus + Clone + 'static,
    I: VcuIo + 'static,
    I::Error: defmt::Format,
    C::Error: defmt::Format,
    S: AppStorage<ApplicationData> + 'static,
    G: GnssReceiver + 'static,
    A: Accelerometer + 'static,
    H: SmsHandler + 'static,
{
    defmt::info!("Edge Plus Controller starting core services...");

    let channel = STATE_CHANNEL.init(PubSubChannel::new());
    let state_pub = channel.publisher().expect("VCU service publisher slot");
    let state_sub = channel.subscriber().expect("Publisher subscriber slot");

    let can_poll_loop = control::can_poll::can_poll_loop(control_ctx.can_bus.clone());
    let vcu_loop = control::vcu_service::start_vcu_service(control_ctx, state_pub);

    // Read scheduling config before consuming app_ctx fields into the closure.
    let sched_config = app_ctx
        .storage
        .read_application_data()
        .unwrap_or_default()
        .asset_tracker_config;

    let publisher_loop = async {
        let mut scheduler = telemetry::scheduler::Scheduler::new(&sched_config);

        let mut publisher = telemetry::publisher::Publisher::new(
            telemetry_ctx,
            state_sub,
            app_ctx.provisioning_info,
            app_ctx.active_bank,
        );
        loop {
            let mode = scheduler.wait_for_next_cycle().await;
            let mut backoff_secs: u64 = 5;
            loop {
                match publisher.publish(mode).await {
                    Ok(()) => break,
                    Err(_e) => {
                        defmt::error!("Publisher: cycle failed, retrying in {} s...", backoff_secs);
                        embassy_time::Timer::after(embassy_time::Duration::from_secs(backoff_secs))
                            .await;
                        backoff_secs = (backoff_secs * 2).min(300);
                    }
                }
            }
        }
    };

    let gnss_loop       = telemetry::gnss_task::gnss_loop(gnss);
    let accel_loop      = telemetry::accel_task::accel_loop(accel);
    let sms_loop        = telemetry::sms::sms_loop(sms);
    let system_log_loop = telemetry::system_log::system_log_loop();

    join5(
        vcu_loop,
        publisher_loop,
        gnss_loop,
        accel_loop,
        join(system_log_loop, join(can_poll_loop, sms_loop)),
    )
    .await;
}
// ─── Startup Banner ──────────────────────────────────────────────────────────

/// Print a startup banner to the defmt log.
///
/// Called once at the very start of the entry point (main), before any
/// hardware is initialised, so the operator immediately sees the device start.
fn print_banner() {
    defmt::println!(" ");
    defmt::println!("┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓");
    defmt::println!("┃                                              ┃");
    defmt::println!("┃         >>  EDGE PLUS CONTROLLER  <<         ┃");
    #[cfg(feature = "port-esp32s3")]
    defmt::println!("┃              Hardware: ESP32-S3              ┃");
    #[cfg(feature = "port-esp32c3")]
    defmt::println!("┃              Hardware: ESP32-C3              ┃");
    #[cfg(feature = "port-stm32f105rb")]
    defmt::println!("┃            Hardware: STM32F105RB             ┃");
    #[cfg(feature = "port-sim")]
    defmt::println!("┃             Hardware: Simulation             ┃");
    defmt::println!(
        "┃               Firmware v{}                ┃",
        env!("CARGO_PKG_VERSION")
    );
    defmt::println!("┃                                              ┃");
    defmt::println!("┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛");
    defmt::println!(" ");
}
