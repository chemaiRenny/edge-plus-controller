//! # ESP32 Common Port (`ports/esp32/common`)
//!
//! Shared driver implementations for all ESP32-based hardware ports.
//!
//! Every driver in this crate is a concrete implementation of a BSP trait
//! (defined in `bsp/`) using `esp-hal` peripherals that are present on both
//! the **ESP32-S3** and **ESP32-C3**. Board-specific wiring (pin numbers, board
//! crate types) is intentionally kept out of this crate.
//!
//! ## For Contributors: How the Three-Crate Layout Works
//!
//! ```text
//! ports/esp32/
//! ├── common/     ← you are here — shared driver code, BSP trait impls
//! ├── esp32s3/    ← thin chip crate: init_hardware() wired to the S3 PCB
//! └── esp32c3/    ← thin chip crate: init_hardware() wired to the C3 PCB
//! ```
//!
//! The chip crates depend on this crate with the matching chip feature:
//!
//! ```toml
//! # In ports/esp32/esp32s3/Cargo.toml:
//! ports_esp32_common = { path = "../common", features = ["esp32s3"] }
//! ```
//!
//! To add support for a new ESP32 variant:
//! 1. Add a feature entry in this crate's `Cargo.toml` (e.g. `esp32c6`).
//! 2. Create `ports/esp32/esp32c6/` following the pattern of `esp32s3/`.
//! 3. Implement `ImmobilizeControl` for the new board's relay pin type.
//!
//! ## Chip Feature Requirement
//!
//! **This crate cannot be compiled without a chip feature.**
//! It is always compiled as a dependency of a chip crate, never standalone.
//! Running `cargo check --package ports_esp32_common` without `--features esp32s3`
//! (or `esp32c3`) will fail because `esp-hal` needs a chip to select a register map.
//!
//! ## Module Overview
//!
//! | Module     | Exported types                        | BSP trait             |
//! |------------|---------------------------------------|-----------------------|
//! | `accel`    | [`EspAccel`]                          | `Accelerometer`       |
//! | `can`      | [`EspCanBus`], tasks                  | `CanBus`              |
//! | `gnss`     | [`EspGnss`]                           | `GnssReceiver`        |
//! | `modem`    | [`EspModem`], [`EspSmsStream`]        | `CellularModem`, `SmsHandler` |
//! | `storage`  | [`EspStorage`]                        | `AppStorage`          |
//! | `vcu_io`   | [`EspVcuIo`], [`ImmobilizeControl`]   | `VcuIo`               |
//! | `watchdog` | [`watchdog_task`]                     | —                     |
//!
//! [`EspHardware`] is the complete hardware bundle returned by each chip
//! port's `init_hardware`. It is generic over `P: ImmobilizeControl` so
//! each board can supply its own relay pin without changing this crate.

#![no_std]
// RPITIT (`impl Trait` in trait method return positions) is required for the
// async BSP trait implementations in every module.
#![feature(impl_trait_in_assoc_type)]

pub mod accel;
pub mod can;
// gnss (lc760z), modem (eg915u + elevate-firmware-esp), and storage
// (elevate-firmware-esp) all currently hardcode esp-hal/esp32s3 in their own
// deps. Only compiled when the esp32s3 feature is active. When those crates
// gain C3 support, also add them to the esp32c3 feature in Cargo.toml.
#[cfg(feature = "esp32s3")]
pub mod gnss;
#[cfg(feature = "esp32s3")]
pub mod modem;
#[cfg(feature = "esp32s3")]
pub mod storage;
pub mod vcu_io;
pub mod watchdog;

pub use accel::EspAccel;
pub use can::EspCanBus;
#[cfg(feature = "esp32s3")]
pub use gnss::EspGnss;
#[cfg(feature = "esp32s3")]
pub use modem::{EspModem, EspSmsStream};
#[cfg(feature = "esp32s3")]
pub use storage::EspStorage;
pub use vcu_io::{EspVcuIo, ImmobilizeControl};
pub use watchdog::watchdog_task;

// ─── Hardware Bundle ──────────────────────────────────────────────────────────

/// Owned bundle of all ESP32 hardware drivers.
///
/// Returned by each chip port's `init_hardware` and immediately decomposed
/// into the domain contexts used by the application (`TelemetryContext`,
/// `ControlContext`, etc.).
///
/// Generic over `P` — the immobilizer relay type — so each board can supply
/// its own concrete implementation of [`ImmobilizeControl`] without changing
/// this crate. In practice, chip port crates publish a convenient type alias:
///
/// ```rust,ignore
/// // In ports/esp32/esp32s3/src/lib.rs:
/// pub type Esp32S3Hardware = EspHardware<elevate_board_esp::boards::a4c::ImmobilizePin>;
/// ```
pub struct EspHardware<P: ImmobilizeControl> {
    // Fields below are gated to esp32s3 because the underlying crates
    // (elevate-firmware-esp, eg915u, lc760z) hardcode esp-hal/esp32s3.
    // Remove each cfg when the corresponding crate gains C3 support.
    #[cfg(feature = "esp32s3")]
    pub modem:   EspModem,
    #[cfg(feature = "esp32s3")]
    pub sms:     EspSmsStream,
    pub can_bus: EspCanBus,
    pub vcu_io:  EspVcuIo<P>,
    #[cfg(feature = "esp32s3")]
    pub gnss:    EspGnss,
    pub accel:   EspAccel,
}
