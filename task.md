# Task Tracker — edge-plus-controller Implementation

## Port Renames ✅
- [x] `ports/stm32` → `ports/stm32f105rb` (chip-specific, VCU decoupled)
- [x] Types: `Stm32CanBus` → `Stm32F105CanBus`, `Stm32VcuIo` → `Stm32F105Gpio`, `NullModem` → `Stm32F105Modem`, `NullStorage` → `Stm32F105Storage`
- [x] Feature flag: `port-stm32` → `port-stm32f105rb`; aliases updated

## Phase 1 — Toolchain & Cargo Setup ✅

- [x] `ports/stm32/rust-toolchain.toml` — nightly-2025-04-21, thumbv7m-none-eabi
- [x] `ports/stm32/Cargo.toml` — STM32F105RB deps
- [x] `ports/stm32/src/lib.rs` — Full STM32 implementation
- [x] `rust-toolchain.toml` — both ARM targets
- [x] `.cargo/config.toml` — STM32 runner + platform aliases
- [x] `ports/esp32s3/rust-toolchain.toml` — channel = "esp"
- [x] `.cargo/config.toml` — add `[unstable] build-std = ["core"]`
- [x] `ports/esp32s3/Cargo.toml` — ESP32-S3 HAL deps + edition 2024
- [x] Workspace `Cargo.toml` — embassy upgrade to 0.7.x
- [x] `partition-table.csv` — copy from roam-edge-xl
- [x] `espflash.toml` — copy from roam-edge-xl
- [x] `ports/esp32s3/src/lib.rs` — call `esp_hal::init()`

## Phase 1.5 — BSP & Configuration Expansion ✅

- [x] `bsp/src/gnss.rs` — `GnssReceiver` trait
- [x] `bsp/src/adc.rs` — `BatteryMonitor` trait
- [x] `bsp/src/led.rs` — `StatusIndicators` trait
- [x] `bsp/src/sensor.rs` — `Temperature` trait
- [x] `bsp/src/system.rs` — `Lifecycle` trait (`reset`, `watchdog`)
- [x] `bsp/src/rtc.rs` — `RealTimeClock` trait
- [x] `bsp/src/motion.rs` — `Accelerometer` trait (high-level events)
- [x] `bsp/src/comms.rs` — `check_sim_status()` on `CellularModem`
- [x] `src/application_data.rs` — `HarshDrivingConfig`, `panic_message`, `lock_status`
- [ ] `ports/esp32s3/src/lib.rs` — latched IO for tamper (currently stubs `Ok(false)`)
- [ ] `src/main.rs` — custom panic handler with flash saving

## Phase 2 — ESP32-S3 TWAI (CAN) ✅

- [x] `ports/esp32s3/Cargo.toml` — elevate-board-esp dep
- [x] `ports/esp32s3/src/lib.rs` — `Esp32S3CanBus` with real TWAI + background rx/tx tasks

## Phase 3 — ESP32-S3 GPIO (VcuIo) ✅

- [x] `ports/esp32s3/src/lib.rs` — `Esp32S3VcuIo` with real GPIO (ignition + immobilizer)

## Phase 4 — ESP32-S3 Modem ✅

- [x] `ports/esp32s3/Cargo.toml` — eg915u + elevate-firmware-esp
- [x] `ports/esp32s3/src/lib.rs` — `Esp32S3Modem` wrapping eg915u (activate, deactivate, register, SMS, SIM status)
- [x] `bsp/src/comms.rs` — extended `CellularModem` with `connect_tcp` + `get_timestamp` + `NullTcpStream`
- [x] `ports/stm32/src/lib.rs` — `NullModem` updated with stub `connect_tcp`/`get_timestamp`
- [x] `ports/sim/src/lib.rs` — `SimModem` updated (Error: (), stub `connect_tcp`/`get_timestamp`)

## Phase 5 — AppContext & Flash Storage ✅
- [x] `bsp/src/storage.rs` — new `AppStorage<T>` trait
- [x] `bsp/src/lib.rs` — `pub mod storage`
- [x] `src/application_data.rs` — switch `ApplicationData` derives from serde → MsgPack/MsgUnpack
- [x] `src/app_context.rs` — `AppContext<S>` generic over `AppStorage<ApplicationData>`
- [x] `ports/sim/src/lib.rs` — `SimStorage<T>` implementation
- [x] `ports/esp32s3/Cargo.toml` — add memory-layout dep
- [x] `ports/esp32s3/src/lib.rs` — `Esp32Storage<T>` + `read_provision_info`
- [x] `ports/stm32/src/lib.rs` — `NullStorage<T>` no-op implementation
- [x] `src/main.rs` — construct `AppContext` and call `start_business_logic()` from all three entry points

## Phase 6 — Telemetry Network Pipeline ✅
- [x] `src/telemetry/client.rs` — `ElevateClient<T, C>` generic over any `Read+Write` stream
- [x] `src/telemetry/mod.rs` — expose `pub mod client`
- [x] `src/telemetry/publisher.rs` — wire TCP → `ElevateClient` → individual v2::Publish per characteristic
- [x] `src/main.rs` — pass `provisioning_info` from `AppContext` to `Publisher::new`

## Phase 7 — OTA Handler ✅
- [x] `ports/esp32s3/Cargo.toml` — esp-hal-ota dep
- [x] `src/app_context.rs` — OtaHandler integration (`Option<OtaHandler>` + `Option<ApplicationStorage>` fields, `with_ota()` builder)
- [x] `src/application_data.rs` — `OtaState` field + `OtaStorage` impl (ESP32 only; `Hash` removed as it conflicted)
- [x] `src/main.rs` — ESP32 entry: `OtaHandler::new()`, `current_bank()`, `mark_boot_successful()`
- [ ] `src/telemetry/publisher.rs` — OTA receive loop (deferred: requires `ElevateClientTx` adapter)

## Phase 8 — GNSS & Odometer ✅
- [x] `bsp/src/gnss.rs` — `NullGnss` added (idles via `core::future::pending()` on STM32/sim)
- [x] `src/telemetry/gnss_state.rs` — `LAST_GNSS` static (`Mutex<CriticalSectionRawMutex, Option<GnssFix>>`)
- [x] `src/telemetry/gnss_task.rs` — `gnss_loop` polling task using `GnssReceiver` trait
- [x] `ports/esp32s3/src/lib.rs` — `Esp32S3Gnss` / `GnssReceiver` impl (LC760z on UART1)
- [x] `ports/stm32f105rb/src/lib.rs` — `NullGnss` in `Stm32F105Hardware`
- [x] `ports/sim/src/lib.rs` — `NullGnss` in `SimHardware`
- [x] `src/main.rs` — `start_business_logic` gains `G: GnssReceiver` + `gnss: G`; uses `join3` with `gnss_loop`
- [x] `src/control/immobilizer.rs` — GNSS speed gate re-enabled; `LAST_GNSS` wired into `safe_to_immobilize`

## Phase 9 — Accelerometer ✅
- [x] `bsp/src/motion.rs` — `NullAccelerometer` added (idles via `core::future::pending()`)
- [x] `ports/esp32s3/Cargo.toml` — `lis2dh12 = { registry = "ttc-shared", version = "0.8.1", features = ["async"] }`
- [x] `ports/esp32s3/src/lib.rs` — `Esp32S3Accel` wrapping `Lis2dh12<I2c<'static, Async>>` + INT1 GPIO; configured Normal/100Hz/IA1 latch; classifies Motion vs Harsh
- [x] `ports/stm32f105rb/src/lib.rs` — `NullAccelerometer` in `Stm32F105Hardware`
- [x] `ports/sim/src/lib.rs` — `NullAccelerometer` in `SimHardware`
- [x] `src/telemetry/accel_task.rs` — `accel_loop` updating `LAST_ACCELEROMETER_INTERRUPT` on every event
- [x] `src/main.rs` — `start_business_logic` gains `A: Accelerometer`; uses `join4` with `accel_loop`

## Phase 10 — Scheduler / State Machine ✅
- [x] `src/telemetry/scheduler.rs` — `Scheduler` FSM with LF/HF/LowVoltage states; motion detection via `LAST_ACCELEROMETER_INTERRUPT`; HF timeout fallback to LF; LF polls for motion every `hf_interval`
- [x] `src/main.rs` — publisher loop now driven by `scheduler.wait_for_next_cycle()` instead of tight loop; config read from flash at startup

## Phase 11 — SMS Handler ✅
- [x] `bsp/src/comms.rs` — `SmsHandler` trait (separate from `CellularModem`) + `ReceivedSms` + `NullSmsStream`
- [x] `ports/esp32s3/src/lib.rs` — `Esp32S3SmsStream` via `eg915u::get_sms_stream()`; concurrent with modem via shared `command_lock`
- [x] `ports/stm32f105rb/src/lib.rs` — `NullSmsStream` idles via `pending()`
- [x] `ports/sim/src/lib.rs` — `NullSmsStream` idles via `pending()`
- [x] `src/telemetry/sms.rs` — `SmsCommand` parser + `handle_sms()` + `sms_loop()` + 7 unit tests
- [x] `src/main.rs` — `H: SmsHandler` param added; `sms_loop` wired into `join5`
- [x] `Cargo.toml` — `[profile.release] lto="thin", opt-level="s", codegen-units=1` (STM32 FLASH fit)
- [x] All three targets verified: sim ✅ stm32 ✅ esp32 ✅

## Phase 12 — Raw BMS CAN Frame Parity ✅
- [x] `bsp/src/can.rs` — added `is_remote: bool` to `CanFrame` (RTR support)
- [x] `ports/esp32s3/src/lib.rs` — `can_to_esp`/`esp_to_can` handle `is_remote`; `Esp32S3CanBus: Clone+Copy`
- [x] `ports/stm32f105rb/src/lib.rs` — `can_frame_to_bxcan` handles `is_remote` via `Frame::new_remote`; `Stm32F105CanBus: Clone+Copy`
- [x] `ports/sim/src/lib.rs` — `SimCanBus: Clone+Copy`
- [x] `src/control/can_poll.rs` — generic `can_poll_loop(impl CanBus)`: every 1s sends empty frames to BMS IDs 256–275 + RTR keepalive to `0x1026105A`; mirrors vcu-firmware `send_rtrs()`
- [x] `src/main.rs` — `C: CanBus + Clone`; `can_poll_loop` wired into `join5` alongside `sms_loop`
- [x] All three targets verified: sim ✅ stm32 ✅ esp32 ✅

## Phase 13 — Verification
- [x] cargo check-sim passes
- [x] cargo build-stm32 passes
- [x] make build-esp passes (esp toolchain + espressif GCC 20251204 linker; see Makefile)
- [ ] Hardware bench tests
