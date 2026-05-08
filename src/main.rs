//! # Edge Plus Controller — Entry Point
//!
//! This is the top-level bootstrapper for the unified MCU/VCU firmware.
//! It is intentionally **thin**: its only jobs are to:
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
//! | Feature        | Target                  | Use-case                          |
//! |----------------|-------------------------|-----------------------------------|
//! | `port-esp32s3` | ESP32-S3 (no_std)       | Production hardware (unified MCU+VCU) |
//! | `port-stm32`   | STM32F105RB (no_std)    | VCU-only board (control, no modem)|
//! | `port-sim`     | Linux (std)             | Development, CI, host-based tests |
//!
//! Exactly **one** port feature must be active per build.
//!
//! ## Architecture Overview
//!
//! ```text
//!   ┌────────────────────────────────────────────────────────────┐
//!   │  main()  [port-specific entry point]                       │
//!   │   init_hardware()  →  build contexts  →  start_business_logic()
//!   └─────────────────────────────┬──────────────────────────────┘
//!                                 │ owns contexts by value
//!   ┌─────────────────────────────▼──────────────────────────────┐
//!   │  start_business_logic()                                     │
//!   │                                                             │
//!   │  ┌─────────────────────┐   PubSubChannel   ┌────────────┐  │
//!   │  │  vcu_loop           │ ─────────────────▶ │ publisher  │  │
//!   │  │  (ControlContext)   │  SharedVehicleState│  loop      │  │
//!   │  │  CAN frames + IO    │                    │(Telemetry  │  │
//!   │  └─────────────────────┘                    │ Context)   │  │
//!   │                                             └────────────┘  │
//!   └────────────────────────────────────────────────────────────┘
//! ```
//!
//! ## Adding a New Port
//!
//! 1. Create `ports/my-platform/` with `Cargo.toml` + `src/lib.rs`.
//! 2. Add it to `workspace.members` in the root `Cargo.toml`.
//! 3. Implement `bsp::can::CanBus`, `bsp::io::VcuIo`, `bsp::comms::CellularModem`.
//! 4. Export an `init_hardware() -> MyHardware` function and a hardware bundle struct.
//! 5. Add `port-my-platform = ["dep:my-platform"]` to root `[features]`.
//! 6. Mirror the `#[cfg(feature = "port-...")]` pattern below in this file.

#![cfg_attr(not(feature = "port-sim"), no_std)]
#![cfg_attr(not(feature = "port-sim"), no_main)]
// RPITIT (`impl Trait` in trait method return positions) requires nightly for now.
// Enabled via rust-toolchain.toml for all crates in the workspace.
#![feature(impl_trait_in_assoc_type)]

#[cfg(feature = "port-stm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    defmt::println!("panic");
    loop {}
}

#[cfg(feature = "port-esp32s3")]
use esp_backtrace as _;

pub mod app_context;
pub mod application_data;
pub mod control;
pub mod telemetry;

use app_context::AppContext;
use application_data::SharedVehicleState;
use bsp::can::CanBus;
use bsp::comms::CellularModem;
use bsp::io::VcuIo;
use bootloader_interface::NvmcProvider;
use control::control_context::ControlContext;
use embassy_futures::join::join;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::pubsub::PubSubChannel;
use static_cell::StaticCell;
use telemetry::telemetry_context::TelemetryContext;

// ─── Shared State Channel ─────────────────────────────────────────────────────

/// Capacity of the vehicle state channel (number of buffered messages).
///
/// A capacity of 1 means the VCU service always publishes the freshest reading.
/// The publisher will receive the latest available state when it wakes up. Old
/// messages are dropped when the buffer is full, which is the correct behaviour:
/// we always want the *most recent* vehicle state, not a queue of stale values.
const STATE_CHANNEL_CAP: usize = 1;
/// Maximum number of simultaneous subscribers (publisher loop + any future readers).
const STATE_CHANNEL_SUBS: usize = 1;
/// Maximum number of simultaneous publishers (VCU service only).
const STATE_CHANNEL_PUBS: usize = 1;

/// The global shared vehicle state channel, allocated in static memory once.
///
/// Type: `PubSubChannel<Mutex, Message, CAPACITY, SUBSCRIBERS, PUBLISHERS>`
///
/// Declared at the module level so its address is stable for the `'static`
/// lifetime required by `Publisher` and `VcuService` subscriber/publisher handles.
static STATE_CHANNEL: StaticCell<
    PubSubChannel<CriticalSectionRawMutex, SharedVehicleState, STATE_CHANNEL_CAP, STATE_CHANNEL_SUBS, STATE_CHANNEL_PUBS>,
> = StaticCell::new();

// ─── ESP32-S3 Entry Point ─────────────────────────────────────────────────────

#[cfg(feature = "port-esp32s3")]
use esp_hal_embassy::main as embassy_main;

/// Entry point for the production ESP32-S3 build.
///
/// `esp_hal_embassy::main` sets up the embassy executor then calls this
/// function. All hardware initialisation is done inside
/// `ports_esp32s3::init_hardware()` — the only place in the codebase that
/// touches the ESP32-S3 HAL directly.
#[cfg(feature = "port-esp32s3")]
#[embassy_main]
async fn main(spawner: embassy_executor::Spawner) {
    let hw = ports_esp32s3::init_hardware(spawner).await;

    let telemetry_ctx = TelemetryContext::new(hw.modem, heapless::String::new());
    let control_ctx = ControlContext::new(hw.can_bus, hw.vcu_io);

    // TODO: once AppContext storage/OTA bindings are implemented for ESP32-S3,
    // construct `app_ctx` here and pass it to `start_business_logic`.
    //
    //   let app_ctx = AppContext::new(provisioning_info, storage, active_bank);
    //   start_business_logic(telemetry_ctx, control_ctx, app_ctx).await;

    let _ = (telemetry_ctx, control_ctx);
}

// ─── STM32F105RB (VCU board) Entry Point ──────────────────────────────────────

/// Entry point for the STM32F105RB VCU board build.
///
/// Uses the standard `embassy_executor::main` macro with the Cortex-M executor
/// (configured via `embassy-executor` features in `ports/stm32/Cargo.toml`).
///
/// The spawner is passed to [`ports_stm32::init_hardware`] so that background
/// CAN RX and TX tasks can be spawned during hardware initialisation.
///
/// # No Modem
///
/// This board is control-only. `ports_stm32::NullModem` is used as the
/// `CellularModem` implementation — it will return `Err(())` on every call,
/// so the publisher loop will back-off and retry, but will never actually
/// transmit anything. This is intentional: the STM32 VCU handles vehicle
/// control; cloud connectivity is the ESP32-S3's responsibility.
#[cfg(feature = "port-stm32")]
#[embassy_executor::main]
async fn main(spawner: embassy_executor::Spawner) {
    let hw = ports_stm32::init_hardware(spawner);

    let telemetry_ctx = TelemetryContext::new(hw.modem, heapless::String::new());
    let control_ctx = ControlContext::new(hw.can_bus, hw.vcu_io);

    // TODO: once AppContext storage bindings are stubbed for STM32
    // (e.g. using `embassy_stm32` flash or an in-memory mock), construct
    // `app_ctx` here and call:
    //
    //   start_business_logic(telemetry_ctx, control_ctx, app_ctx).await;

    let _ = (telemetry_ctx, control_ctx);
    core::future::pending::<()>().await;
}

// ─── Linux Simulation Entry Point ─────────────────────────────────────────────

/// Entry point for the Linux simulation build.
///
/// Uses the `embassy_executor::main` macro which sets up a std-compatible
/// async executor. All hardware is provided by
/// [`ports_sim::init_hardware`], which returns mock implementations of every
/// BSP trait.
#[cfg(feature = "port-sim")]
#[embassy_executor::main]
async fn main(_spawner: embassy_executor::Spawner) {
    let hw = ports_sim::init_hardware();

    let telemetry_ctx = TelemetryContext::new(hw.modem, heapless::String::new());
    let control_ctx = ControlContext::new(hw.can_bus, hw.vcu_io);

    // TODO: once AppContext storage/OTA are stubbed for simulation (e.g. using
    // an in-memory flash mock), construct `app_ctx` and call:
    //
    //   start_business_logic(telemetry_ctx, control_ctx, app_ctx).await;
    //
    // For now, suppress unused-variable warnings and park the executor.
    let _ = (telemetry_ctx, control_ctx);
    core::future::pending::<()>().await;
}

// ─── Core Business Logic ──────────────────────────────────────────────────────

/// Start all application services concurrently and run forever.
///
/// This is the **single hand-off point** between the port (hardware) layer and
/// the application (business logic) layer. It owns all three domain contexts
/// for its entire lifetime.
///
/// # Concurrency Model
///
/// We use `embassy_futures::join` rather than spawning separate
/// `#[embassy_executor::task]` tasks. This is deliberate: embassy tasks do not
/// support generic type parameters, and our services are generic over BSP
/// traits. `join` keeps everything in one statically-dispatched task with zero
/// dynamic dispatch (`dyn Trait`).
///
/// # State Sharing
///
/// The VCU service and Publisher communicate through an
/// [`embassy_sync::pubsub::PubSubChannel`]. The VCU service holds the
/// [`Publisher`][embassy_sync::pubsub::Publisher] handle and writes the latest
/// [`SharedVehicleState`] after every CAN frame or IO poll. The telemetry
/// publisher loop holds a [`Subscriber`][embassy_sync::pubsub::Subscriber]
/// and reads the freshest value when it wakes up to publish.
///
/// ```text
///   VcuService  ──[PubSub publish]──▶  SharedVehicleState  ──[subscribe]──▶  Publisher
/// ```
///
/// # Type Parameters
///
/// | Param | Bound                    | Description                      |
/// |-------|--------------------------|----------------------------------|
/// | `M`   | [`CellularModem`]        | Cellular network driver          |
/// | `C`   | [`CanBus`]               | CAN bus driver                   |
/// | `I`   | [`VcuIo`]                | VCU GPIO driver                  |
/// | `N`   | [`NvmcProvider`]         | On-chip flash driver             |
/// | `SPI` | *(any)*                  | External flash SPI (placeholder) |
#[allow(dead_code)]
pub async fn start_business_logic<M, C, I, N, SPI>(
    telemetry_ctx: TelemetryContext<M>,
    control_ctx: ControlContext<C, I>,
    _app_ctx: AppContext<N, SPI>,
) where
    M: CellularModem + 'static,
    C: CanBus + 'static,
    I: VcuIo + 'static,
    I::Error: defmt::Format,
    C::Error: defmt::Format,
    N: NvmcProvider + 'static,
    SPI: 'static,
{
    defmt::info!("Edge Plus Controller starting core services...");

    // Initialise the shared state channel in static memory.
    //
    // `StaticCell::init` is called exactly once — if called twice it panics,
    // which is the correct behaviour (it would indicate a programming error).
    let channel = STATE_CHANNEL.init(PubSubChannel::new());
    let state_pub = channel.publisher().expect("VCU service publisher slot");
    let state_sub = channel.subscriber().expect("Publisher subscriber slot");

    // ── VCU service ───────────────────────────────────────────────────────────
    //
    // Owns `ControlContext` exclusively. Parses CAN frames and polls IO pins,
    // then writes the latest `SharedVehicleState` snapshot to `state_pub`.
    // This loop never yields back to the executor voluntarily — it is always
    // blocked on either `CanBus::receive()` or an IO read.
    let vcu_loop = control::vcu_service::start_vcu_service(control_ctx, state_pub);

    // ── Publisher loop ────────────────────────────────────────────────────────
    //
    // Owns `TelemetryContext` and `AppContext`. Wakes every 30 s (configurable),
    // reads the latest `SharedVehicleState` from `state_sub`, collects GNSS and
    // core vitals, then publishes the payload over the cellular network.
    //
    // On any network error the publisher logs the failure and retries after a
    // short back-off. It never panics or resets the executor.
    let publisher_loop = async {
        let mut publisher = telemetry::publisher::Publisher::new(telemetry_ctx, state_sub);
        loop {
            if let Err(_e) = publisher
                .publish(elevate_characteristics::core::OperatingMode::LF)
                .await
            {
                defmt::error!("Publisher: cycle failed, retrying in 5 s...");
                embassy_time::Timer::after(embassy_time::Duration::from_secs(5)).await;
            }
        }
    };

    // Drive both futures concurrently within the same executor task.
    join(vcu_loop, publisher_loop).await;
}
