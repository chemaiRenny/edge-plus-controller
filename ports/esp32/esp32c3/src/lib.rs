//! # ESP32-C3 Hardware Port (`ports/esp32/esp32c3`)
//!
//! **Status: stub — pending board crate support.**
//!
//! This crate follows the same structure as `ports/esp32/esp32s3` and will
//! provide a concrete `init_hardware` for the ESP32-C3 variant of the
//! roam-edge-xl PCB once the board crate is updated.
//!
//! ## What is already done
//!
//! All driver logic (CAN, modem, GNSS, accelerometer, storage, VCU IO) lives
//! in [`ports_esp32_common`] and is **shared** — it compiles for ESP32-C3
//! today (chip feature `esp32c3` is supported by `esp-hal` and propagated
//! correctly through the feature graph).
//!
//! ## What is missing
//!
//! 1. **Board crate entry for the C3 PCB.**
//!    Add `boards::edge_c3::Board` to `elevate-board-esp` (branch `"roam"`)
//!    that maps the C3 GPIO numbers for this PCB. Mirror the structure of
//!    `boards::a4c` in that crate.
//!
//! 2. **`ImmobilizeControl` impl.**
//!    Implement `ports_esp32_common::ImmobilizeControl` for the new board's
//!    relay pin type. See the S3 port's `src/lib.rs` for the three-line
//!    pattern.
//!
//! 3. **`init_hardware`.**
//!    Fill in `init_hardware` below following `ports/esp32/esp32s3/src/lib.rs`
//!    as the reference. The only differences are:
//!    - Call `edge_c3::Board::build(peripherals)` instead of `a4c::Board`.
//!    - The C3 uses `riscv32imc-unknown-none-elf` as its target triple.
//!    - No PSRAM — tune `task-arena-size-*` in Cargo.toml if needed.
//!
//! 4. **Root wiring.**
//!    - Uncomment `port-esp32c3` in the root `Cargo.toml` `[features]`.
//!    - Add the `#[cfg(feature = "port-esp32c3")]` entry point in `src/main.rs`.
//!    - Add `build-esp-c3` / `flash-esp-c3` aliases to `.cargo/config.toml`.

#![no_std]
#![feature(impl_trait_in_assoc_type)]

pub use ports_esp32_common::{
    EspAccel, EspCanBus, EspGnss, EspModem, EspSmsStream, EspStorage, EspVcuIo,
};

// ─── Hardware Bundle ──────────────────────────────────────────────────────────

// TODO: Replace `()` with the C3 board's ImmobilizePin type once the board
// crate is updated and ImmobilizeControl is implemented for it.
//
//   pub type Esp32C3Hardware = EspHardware<edge_c3::ImmobilizePin>;

// ─── Factory ──────────────────────────────────────────────────────────────────

// TODO: Implement init_hardware once the board crate is available.
//
// pub async fn init_hardware(spawner: embassy_executor::Spawner) -> Esp32C3Hardware {
//     let peripherals = esp_hal::init(esp_hal::Config::default());
//     let board = elevate_board_esp::boards::edge_c3::Board::build(peripherals);
//     // ... mirror the esp32s3 init_hardware pattern ...
// }
