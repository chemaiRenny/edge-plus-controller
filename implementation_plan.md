# Implementation Plan — `edge-plus-controller`
### Unified MCU + VCU Firmware on ESP32-S3 (multi-platform)
*Last updated: 2026-05-05*

---

## Overview

Migrate `mcu-firmware` (nRF52840) and `vcu-firmware` (STM32F105RB) into a single
unified firmware binary targeting the **ESP32-S3** (production), with the STM32F105RB
as a secondary control-only build target and Linux simulation for CI.

**Architecture:** Hexagonal (ports & adapters). Core business logic in `src/` depends
only on BSP traits. Platform code lives entirely in `ports/`.

**Folder discipline:**
- `src/control/` — vehicle-physical concerns (CAN, GPIO, immobilizer). Zero imports from `src/telemetry/`.
- `src/telemetry/` — cloud concerns (modem, publisher, SMS, scheduler). Reads vehicle state via `PubSubChannel`.
- `bsp/` — trait definitions only. No `std`, no HAL.
- `ports/` — concrete HAL implementations. Never imported by `src/`.

---

## Platform Matrix

| Build target | Feature flag | Toolchain | Status |
|---|---|---|---|
| ESP32-S3 (production) | `port-esp32s3` | `esp` channel (Espressif fork) | 🔴 Stubs only |
| STM32F105RB (VCU board) | `port-stm32` | `nightly-2025-04-21` | 🟡 Implemented, needs compile verify |
| Linux simulation | `port-sim` | `nightly-2025-04-21` | 🟢 Complete |

---

## Phase 1 — Toolchain & Cargo Setup

**Goal:** `cargo build-stm32` and `cargo check-sim` pass. `cargo build-esp` links.

### 1.1 Toolchain Files
- Workspace `rust-toolchain.toml`: `channel = "nightly-2025-04-21"`, targets `thumbv7m-none-eabi` + `thumbv7em-none-eabihf`. ✅ Done.
- Create `ports/esp32s3/rust-toolchain.toml`: `channel = "esp"`.
  The Xtensa target does NOT exist in upstream nightly. ⬜ TODO.

### 1.2 `.cargo/config.toml`
- ✅ STM32 runner: `probe-rs run --chip STM32F105RB`
- ✅ All platform aliases added
- ⬜ Add `[unstable] build-std = ["core"]` — mandatory for ESP32-S3 esp toolchain

### 1.3 `ports/esp32s3/Cargo.toml` — Add HAL deps
```toml
esp-hal          = { version = "1.0.0-rc.0", features = ["esp32s3", "defmt", "unstable"] }
esp-hal-embassy  = { version = "0.9.0", features = ["esp32s3", "defmt"] }
esp-backtrace    = { version = "0.15.1", features = ["esp32s3", "exception-handler", "defmt"] }
embedded-can     = "0.4.1"
embassy-executor = { version = "0.7.0", features = ["task-arena-size-12288", "defmt"] }
embassy-time     = "0.4.0"
defmt            = "0.3.8"

[patch.crates-io]
esp-hal = { git = "https://github.com/technocreatives/esp-hal.git", branch = "1.0.0-rc.0" }
```
Update edition: `2021` → `2024`.

### 1.4 Workspace Embassy Upgrade
> ⚠️ `esp-hal 1.0.0-rc.0` requires `embassy 0.7.x`. Workspace is on `0.5`.

```toml
embassy-executor = { version = "0.7.0", features = ["task-arena-size-12288", "defmt"] }
embassy-sync     = { version = "0.7.0", features = ["defmt"] }
embassy-time     = { version = "0.4.0", features = ["defmt", "defmt-timestamp-uptime"] }
embassy-futures  = { version = "0.1.1", features = ["defmt"] }
```
`ports/stm32/Cargo.toml` pins `0.5` locally — OK since it's an optional dep.

### 1.5 Copy from `roam-edge-xl/`
- `partition-table.csv` — same PCB, same flash layout
- `espflash.toml` — flash chip config

### 1.6 `ports/esp32s3/src/lib.rs` — Call `esp_hal::init()`
```rust
pub fn init_hardware() -> Esp32S3Hardware {
    let _p = esp_hal::init(esp_hal::Config::default());
    Esp32S3Hardware { /* stubs */ }
}
```

---

## Phase 1.5 — BSP & Configuration Expansion (Feature Parity)

**Goal:** Establish all missing hardware abstractions and configuration schemas to match legacy `mcu-firmware` and `vcu-firmware` capabilities.

### 1.5.1 New BSP Traits (`bsp/src/`)
Add the following traits to ensure `src/` remains hardware-agnostic while accessing all `roam-edge-xl` features:
- **`gnss.rs`**: `GnssReceiver` trait (to support external `Lc760z` module on UART1).
- **`adc.rs`**: `BatteryMonitor` trait (Internal/Backup and External/Vehicle voltage).
- **`led.rs`**: `StatusIndicators` trait (`power`, `conn`, `gnss` LEDs).
- **`sensor.rs`**: `Temperature` trait (internal MCU temperature).
- **`system.rs`**: `Lifecycle` trait with `reset()` and `watchdog_feed()` methods.
- **`rtc.rs`**: `RealTimeClock` trait (persistent time tracking when modem is offline).
- **`motion.rs`**: `Accelerometer` trait (high-level events: `MotionDetected`, `CrashDetected`).

### 1.5.2 Configuration & Telemetry Parity
- Update `src/application_data.rs` to include:
  - `HarshDrivingConfig` (Acceleration, Braking, Cornering, Accident, Battery Drop thresholds).
  - `PanicMessageStorage` (1024-byte string for crash logging).
  - `lock_status` (latched state across reboots).
- Update `bsp::comms::CellularModem` to include `check_sim_status()` to support `SimCardNotDetected` lock logic.

### 1.5.3 VCU IO Latching & Edge Detection
- The `VcuIo` implementation in `ports/` MUST use GPIO edge interrupts or hardware latches for `tamper` and `ignition` signals.
- This prevents the "polling gap" bug where transient 1ms tamper events are missed if they occur while the `vcu_service` is awaiting a CAN frame.

---

## Phase 2 — ESP32-S3 TWAI (CAN)

**Goal:** Real CAN frames reach `SharedVehicleState`.

```rust
pub struct Esp32S3CanBus { rx: TwaiRx<'static, Async>, tx: TwaiTx<'static, Async> }
```
Init:
```rust
let can_config = TwaiConfiguration::new(
    p.TWAI0, can_pins.rx, can_pins.tx, BaudRate::B500K, TwaiMode::Normal,
).into_async().start();
```
Pin source: `elevate-board-esp` crate, `boards::a4c::CanPins`.

---

## Phase 3 — ESP32-S3 GPIO (`VcuIo`)

```rust
pub struct Esp32S3VcuIo {
    ignition:    esp_hal::gpio::Input<'static>,
    immobilizer: esp_hal::gpio::Output<'static>,
    tamper_pcb:  esp_hal::gpio::Input<'static>,
    tamper_conn: esp_hal::gpio::Input<'static>,
}
```
Pin numbers from `elevate-board-esp::boards::a4c`.

---

## Phase 4 — ESP32-S3 Modem (`CellularModem`)

Add deps:
```toml
eg915u             = { registry = "elevate-shared", version = "0.1.2" }
elevate-firmware-esp = { git = "...", branch = "roam", features = ["eg915u"] }
```

Extend `bsp/src/comms.rs` with additional methods:
```rust
async fn get_timestamp(&mut self) -> Result<RtcDateTime, Self::Error>;
async fn query_imei(&mut self)    -> Result<heapless::String<20>, Self::Error>;
async fn query_iccid(&mut self)   -> Result<heapless::String<22>, Self::Error>;
async fn open_tcp(&mut self, host: &str, port: u16) -> Result<(), Self::Error>;
async fn write_tcp(&mut self, data: &[u8]) -> Result<usize, Self::Error>;
async fn read_tcp(&mut self, buf: &mut [u8]) -> Result<usize, Self::Error>;
async fn close_tcp(&mut self) -> Result<(), Self::Error>;
```
`NullModem` (STM32) returns `Err(())` for all TCP methods.

---

## Phase 5 — AppContext & Flash Storage

**Problem:** `bootloader_interface::Storage` is nRF-only. ESP32 uses `esp-storage`.

**Solution:** Add a storage trait to `bsp/`:
```rust
// bsp/src/storage.rs
pub trait AppStorage {
    type Error;
    fn read(&self) -> Result<ApplicationData, Self::Error>;
    fn write(&mut self, data: &ApplicationData) -> Result<(), Self::Error>;
}
```
Implementations:
- `Esp32Storage` — uses `esp-storage`
- `Stm32Storage` — stub (STM32 flash TBD)
- `SimStorage` — in-memory

Update `AppContext`:
```rust
pub struct AppContext<S: AppStorage> {
    pub provisioning_info: &'static ProvisionInfo,
    pub storage: S,
    pub active_bank: ApplicationBank,
}
```

Provisioning: replace `ProvisionInfo::from_uicr()` (nRF) with ESP32 NVS partition read.

**Acceptance criteria:** `start_business_logic()` called from all `main()` functions.

---

## Phase 6 — Telemetry Network Pipeline

Wire `Publisher::publish()` through `Esp32S3Modem`:
1. `modem.activate()` → network up
2. `modem.get_timestamp()` → `parse_cclk_timestamp()`
3. `modem.open_tcp(url, port)` → TCP connection
4. Serialise `SharedVehicleState` + GNSS → `modem.write_tcp(payload)`
5. `modem.read_tcp()` → parse server requests (lock, OTA, reboot, odometer)

---

## Phase 7 — OTA Handler

```toml
esp-hal-ota = { version = "=0.4.4", features = ["esp32s3"] }
esp-storage = { version = "0.5.0", features = ["esp32s3"] }
```
Use `esp-hal-ota` to receive OTA chunks, write to `ota_1` partition, commit on
success. Reboot into new firmware.

---

## Phase 8 — GNSS & Odometer

**Goal:** Persistent odometer tracking using external GNSS module.

New file `src/telemetry/gnss_state.rs`:
```rust
pub struct SharedGnssState {
    pub latitude: f32,
    pub longitude: f32,
    pub speed_kmh: f32,
    pub fix_quality: u8,
}
pub static LAST_GNSS: Mutex<CriticalSectionRawMutex, Option<SharedGnssState>> = Mutex::new(None);
```

New file `src/telemetry/gnss_task.rs`: 
- Calls `bsp::gnss::GnssReceiver::get_fix()` periodically.
- Updates `LAST_GNSS`.
- Updates `GnssOdometer` state.

Port `GnssOdometer` from `mcu-firmware`. Re-enable `safe_to_immobilize()` speed gate using `LAST_GNSS`.

---

## Phase 9 — Accelerometer

**Goal:** Motion-triggered telemetry and harsh driving detection.

New file `src/telemetry/accel_task.rs`:
- Uses `bsp::motion::Accelerometer` trait.
- On motion event: signal `HF_TRIGGER`.
- Monitor for harsh driving events (Acceleration, Braking, Cornering) based on `HarshDrivingConfig`.
- Update `LAST_ACCELEROMETER_INTERRUPT` (already in `immobilizer.rs`).

---

## Phase 10 — Operating Mode State Machine

New file `src/telemetry/scheduler.rs`:
```rust
pub enum OperatingMode { HighFrequency, LowFrequency, StationaryPowered, LowVoltage }

pub struct Scheduler { mode: OperatingMode, stationary_since: Option<Instant> }

impl Scheduler {
    /// Returns (mode, delay_until_next_publish)
    pub async fn next_wake(&mut self, config: &RoamConfig) -> (OperatingMode, Duration) { ... }
}
```

Transitions (ported from `mcu-firmware/src/main.rs::high_frequency()`):
- `HF_TRIGGER` signal → HF for `high_frequency_trigger_timeout`
- Ignition on → HF
- Stationary + powered > 12 h → `StationaryPowered`
- `bsp::adc::BatteryMonitor::external_voltage()` < `low_voltage_threshold` → `LowVoltage`

Update `start_business_logic()`:
```rust
let mut scheduler = Scheduler::new();
loop {
    let (mode, wait) = scheduler.next_wake(&config).await;
    Timer::after(wait).await;
    publisher.publish(mode).await;
}
```

---

## Phase 11 — SMS Handler

Port `mcu-firmware/src/sms.rs` into `src/telemetry/sms.rs`:

| Command | Action |
|---|---|
| `test 7182 ggps` | Reply with `LAST_GNSS` coordinates |
| `test 7182 getio` | Reply with immobilizer state |
| `test 7182 setdigout 0/1` | Set `PENDING_LOCK_REQUEST` |
| `test 7182 cpureset` | Soft reset |
| `test 7182 getimei` | Reply with IMEI |
| `test 7182 getlockreason` | Reply with last `LockReason` |

Add SMS task to `start_business_logic()` join:
```rust
join3(vcu_loop, publisher_loop, sms_loop).await;
```

---

## Phase 12 — Raw BMS CAN Frame Parity

These IDs are NOT in the DBC. Add raw frame handlers to `src/control/can_logic/mod.rs`:

| Extended ID | Content | `SharedVehicleState` field |
|---|---|---|
| `0x10250900` | NTC 1–4 (LE i16, × 10ths °C − 273.1) | `battery_ntc` |
| `0x10250901` | NTC 5–6 | `battery_ntc` |
| `0x10251000–04` | Cell volts (LE u16 mV, 4 per frame) | `battery_cell_volts` |
| `0x10250300` | SOC + GSOC (bytes 0–1) | `battery_soc_temp` |
| `0x10250200` | FET status bitmask | new field: `discharge_fet_on` |
| `0x10250700–01` | Battery serial ASCII (13 bytes) | `battery_serial` |
| `0x10251100` | Pack voltage + current (LE) | `battery_charge` |
| `0x10251300` | Ping | Reply `0x10251301` (outbound) |

Outbound CAN send task (periodic, 5 s):
- `0x10251200–03` — Tracker UID
- `0x10251204` — Firmware version
- `0x10251205–06` — ICCID (BCD)
- `0x10250002` — Immobilizer status

---

## Phase 13 — Verification

### Automated
```bash
cargo check-sim                    # fast, no hardware
cargo test --features port-sim     # unit tests
cargo build-stm32                  # STM32 compile check
cargo build-esp                    # ESP32-S3 compile check
```

### Hardware Bench
1. STM32 flash → CAN frames in RTT log
2. ESP32-S3 flash → CAN + GPS + modem init
3. Cloud telemetry visible in Elevate dashboard
4. Lock command → relay actuates
5. OTA update succeeds, device reboots into new binary
6. SMS `ggps` returns live GPS

### CI Rules to Enforce
- `src/control/` must not import `src/telemetry/` (grep check)
- No `dyn Trait` in `src/` or `ports/` (`cargo clippy`)
- No bare `unwrap()` in production paths

---

## Completed vs TODO

### ✅ Done
| File | Description |
|---|---|
| `src/control/can_logic/mod.rs` | Full DBC frame parser |
| `src/control/vcu_service.rs` | CAN + IO loop |
| `src/control/immobilizer.rs` | Logic present (GPS gate bypassed) |
| `src/telemetry/publisher.rs` | Serialisation scaffold |
| `ports/sim/src/lib.rs` | Full mock |
| `ports/stm32/src/lib.rs` | STM32F105RB full impl |
| `ports/stm32/Cargo.toml` | STM32 deps |
| `ports/stm32/rust-toolchain.toml` | Correct nightly |
| `rust-toolchain.toml` | Both ARM targets |
| `.cargo/config.toml` | All platforms + aliases |
| `src/main.rs` | ESP32-S3 + STM32 + sim entry points |

### ⬜ TODO (by phase)
| File | Phase |
|---|---|
| `ports/esp32s3/rust-toolchain.toml` | 1 |
| `ports/esp32s3/Cargo.toml` | 1 |
| `ports/esp32s3/src/lib.rs` | 1–4 |
| `partition-table.csv` | 1 |
| `espflash.toml` | 1 |
| `bsp/src/comms.rs` | 4 (extend trait) |
| `bsp/src/storage.rs` | 5 (new) |
| `src/app_context.rs` | 5 |
| `src/telemetry/gnss_state.rs` | 8 (new) |
| `src/telemetry/gnss_task.rs` | 8 (new) |
| `src/telemetry/scheduler.rs` | 10 (new) |
| `src/telemetry/sms.rs` | 11 |
| `src/control/can_logic/mod.rs` | 12 (raw BMS IDs) |
