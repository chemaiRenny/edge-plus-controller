# Task Tracker — edge-plus-controller Implementation

## Phase 1 — Toolchain & Cargo Setup

- [x] `ports/stm32/rust-toolchain.toml` — nightly-2025-04-21, thumbv7m-none-eabi
- [x] `ports/stm32/Cargo.toml` — STM32F105RB deps
- [x] `ports/stm32/src/lib.rs` — Full STM32 implementation
- [x] `rust-toolchain.toml` — both ARM targets
- [x] `.cargo/config.toml` — STM32 runner + platform aliases
- [x] `ports/esp32s3/rust-toolchain.toml` — channel = "esp"
- [x] `.cargo/config.toml` — add `[unstable] build-std = ["core"]`
- [x] `ports/esp32s3/Cargo.toml` — ESP32-S3 HAL deps + edition 2024
- [x] Workspace `Cargo.toml` — embassy upgrade to 0.7.x (fixed via 0.5.0-v0.6.0 mix)
- [x] `partition-table.csv` — copy from roam-edge-xl
- [x] `espflash.toml` — copy from roam-edge-xl
- [x] `ports/esp32s3/src/lib.rs` — call `esp_hal::init()`

## Phase 1.5 — BSP & Configuration Expansion (Feature Parity)
- [ ] `bsp/src/gnss.rs` — new `GnssReceiver` trait
- [ ] `bsp/src/adc.rs` — new `BatteryMonitor` trait
- [ ] `bsp/src/led.rs` — new `StatusIndicators` trait
- [ ] `bsp/src/sensor.rs` — new `Temperature` trait
- [ ] `bsp/src/system.rs` — new `Lifecycle` trait (`reset`, `watchdog`)
- [ ] `bsp/src/rtc.rs` — new `RealTimeClock` trait
- [ ] `bsp/src/motion.rs` — new `Accelerometer` trait (high-level events)
- [ ] `bsp/src/comms.rs` — add `check_sim_status()` to `CellularModem`
- [ ] `src/application_data.rs` — add `HarshDrivingConfig`, `PanicMessageStorage`, and `lock_status`
- [ ] `ports/esp32s3/src/lib.rs` — implement latched IO for `VcuIo`
- [ ] `src/main.rs` — implement custom panic handler with flash saving

## Phase 2 — ESP32-S3 TWAI (CAN)
- [ ] `ports/esp32s3/Cargo.toml` — add elevate-board-esp dep
- [ ] `ports/esp32s3/src/lib.rs` — implement Esp32S3CanBus with real TWAI

## Phase 3 — ESP32-S3 GPIO (VcuIo)
- [ ] `ports/esp32s3/src/lib.rs` — implement Esp32S3VcuIo with real GPIO

## Phase 4 — ESP32-S3 Modem
- [ ] `bsp/src/comms.rs` — extend CellularModem trait (TCP, IMEI, ICCID, timestamp)
- [ ] `ports/stm32/src/lib.rs` — update NullModem for new methods
- [ ] `ports/sim/src/lib.rs` — update SimModem for new methods
- [ ] `ports/esp32s3/Cargo.toml` — add eg915u + elevate-firmware-esp
- [ ] `ports/esp32s3/src/lib.rs` — implement Esp32S3Modem

## Phase 5 — AppContext & Flash Storage
- [ ] `bsp/src/storage.rs` — new AppStorage trait
- [ ] `bsp/src/lib.rs` — re-export storage
- [ ] `src/app_context.rs` — update to use AppStorage trait
- [ ] `ports/sim/src/lib.rs` — SimStorage implementation
- [ ] `ports/esp32s3/src/lib.rs` — Esp32Storage implementation
- [ ] `src/main.rs` — call start_business_logic() from all entry points

## Phase 6 — Telemetry Network Pipeline
- [ ] `src/telemetry/publisher.rs` — wire TCP stack through modem trait

## Phase 7 — OTA Handler
- [ ] `ports/esp32s3/Cargo.toml` — esp-hal-ota dep
- [ ] `src/app_context.rs` — OtaHandler integration

## Phase 8 — GNSS & Odometer
- [ ] `src/telemetry/gnss_state.rs` — SharedGnssState + LAST_GNSS static
- [ ] `src/telemetry/gnss_task.rs` — GNSS polling task (using `GnssReceiver` trait)
- [ ] `ports/esp32s3/src/lib.rs` — implement `GnssReceiver` (LC760z on UART1)
- [ ] `src/control/immobilizer.rs` — re-enable speed gate

## Phase 9 — Accelerometer
- [ ] `ports/esp32s3/Cargo.toml` — lis2dh12 dep
- [ ] `src/telemetry/accel_task.rs` — accelerometer task (using high-level `Accelerometer` trait)
- [ ] `ports/esp32s3/src/lib.rs` — implement `Accelerometer` (LIS2DH12 on I2C)

## Phase 10 — Scheduler / State Machine
- [ ] `src/telemetry/scheduler.rs` — HF/LF/StationaryPowered/LowVoltage FSM
- [ ] `src/main.rs` — wire scheduler into publisher loop

## Phase 11 — SMS Handler
- [ ] `src/telemetry/sms.rs` — port from mcu-firmware/src/sms.rs

## Phase 12 — Raw BMS CAN Frame Parity
- [ ] `src/control/can_logic/mod.rs` — add raw extended-ID BMS frames
- [ ] `src/application_data.rs` — add discharge_fet_on field
- [ ] `ports/esp32s3/src/lib.rs` — outbound CAN send task

## Phase 13 — Verification
- [ ] cargo check-sim passes
- [ ] cargo build-stm32 passes
- [ ] cargo build-esp passes
- [ ] Hardware bench tests
