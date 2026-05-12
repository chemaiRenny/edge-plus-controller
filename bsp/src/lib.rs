//! # Board Support Package (BSP)
//!
//! This crate defines the **abstract hardware contracts** for the `edge-plus-controller`.
//! It contains no concrete hardware code — only traits and shared data types.
//!
//! ## Purpose
//!
//! The BSP decouples the core application logic from any specific hardware platform.
//! The core (`src/`) only ever speaks to these traits; the concrete implementations
//! live in the `ports/` crates (e.g. `ports/esp32s3`, `ports/sim`).
//!
//! ## Modules
//!
//! | Module   | Trait              | Purpose                                      |
//! |----------|--------------------|----------------------------------------------|
//! | `can`    | `CanBus`           | Send/receive raw CAN frames                  |
//! | `io`     | `VcuIo`            | Read physical IO pins (ignition, tamper)     |
//! | `comms`  | `CellularModem`    | Cellular networking (TCP, SMS, SIM status)   |
//! | `gnss`   | `GnssReceiver`     | GNSS position and speed                      |
//! | `adc`    | `BatteryMonitor`   | Internal and external voltage readings       |
//! | `led`    | `StatusIndicators` | Power, connectivity, GNSS status LEDs        |
//! | `sensor` | `Temperature`      | MCU die temperature                          |
//! | `system` | `Lifecycle`        | Watchdog feed and soft reset                 |
//! | `rtc`    | `RealTimeClock`    | Persistent wall-clock time                  |
//! | `motion`   | `Accelerometer`    | Motion detection and harsh driving events    |
//! | `storage`  | `AppStorage`       | Persistent application data (flash)          |

#![no_std]

pub mod adc;
pub mod can;
pub mod comms;
pub mod gnss;
pub mod io;
pub mod led;
pub mod motion;
pub mod rtc;
pub mod sensor;
pub mod storage;
pub mod system;
