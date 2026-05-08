# Architecture & Phase 1 Plan Review
### `edge-plus-controller` — Deep Technical Review
*Reviewed: 2026-05-05*

---

## Part A: Architecture Review

### A.1 Strengths — What Is Excellent ✅

#### `control/` and `telemetry/` Decoupling
This is the single most important architectural decision in the entire project and it
is done correctly. The separation enforces:

```
src/
├── control/          ← "What the bike is doing"
│   ├── mod.rs
│   ├── control_context.rs   ← owns CAN bus + GPIO exclusively
│   ├── vcu_service.rs       ← CAN ingestion + IO polling loop
│   ├── immobilizer.rs       ← relay actuation logic
│   └── can_logic/           ← pure deterministic frame parser (no async, no I/O)
│
└── telemetry/        ← "Reporting the bike to the cloud"
    ├── mod.rs
    ├── telemetry_context.rs  ← owns modem exclusively
    ├── publisher.rs          ← cloud upload state machine
    └── sms.rs                ← outbound SMS alerts
```

**Why this is right:**
- `control/` has zero imports from `telemetry/`. It only writes to `SharedVehicleState`.
- `telemetry/` has zero imports from `control/` except `immobilizer::PENDING_LOCK_REQUEST`
  (a static Mutex — acceptable as a cross-boundary signal).
- `can_logic/` is pure: no async, no side effects, fully unit-testable on any host.
- The contexts (`ControlContext`, `TelemetryContext`) enforce exclusive hardware
  ownership at the type system level. Zero runtime locking on the modem or CAN bus.

This maps perfectly to the domain — the bike doesn't care about the cloud, and the
cloud publisher doesn't need to know how a CAN frame is parsed.

#### Static Generics (No `dyn Trait`)
Correct choice. At `xtensa-esp32s3-none-elf`, vtable dispatch has a measurable
cost and `dyn Trait` prevents the compiler from inlining critical paths. The full
monomorphisation happens once per build.

#### `PubSubChannel` as IMC Replacement
Correctly chosen over `Watch`. Capacity-1 with `publish_immediate` (drop-oldest)
gives exactly the semantics needed: the publisher always reads the **freshest**
vehicle state, and the VCU service never blocks waiting for the publisher to consume.

#### `can_logic/` as a Pure Parser
Making `handle_frame()` a pure function (`&CanFrame, &mut SharedVehicleState`) is
excellent. It is synchronous, has no async boundary, and can be unit tested with
zero HAL involvement:
```rust
let mut state = SharedVehicleState::default();
let frame = CanFrame { id: 0x..., data: [...], ... };
handle_frame(&frame, &mut state);
assert_eq!(state.battery_charge.unwrap().voltage, 48.0);
```
This should be done extensively.

---

### A.2 Architecture Issues & Recommendations

#### Issue A.2.1 — `immobilizer.rs` Crosses the Boundary (Minor)
`immobilizer::check_for_immobilize_request()` is in `control/` but takes a
`Storage<N>` parameter which belongs to `AppContext` (a telemetry/app-level concern).
The publisher's `handle_lock_request()` sets `PENDING_LOCK_REQUEST`, and the VCU
service is meant to call `check_for_immobilize_request()` — but `vcu_service.rs`
does **not** currently call it, because it has no access to `Storage`.

**Recommendation:** Move `PENDING_LOCK_REQUEST` into `ControlContext` as a field
(or pass it as a parameter to `start_vcu_service`). The lock state persist call
(`storage.write_application_data()`) should happen in the publisher loop after the
channel signals it, not inside the VCU service. This keeps `ControlContext` free of
flash storage.

#### Issue A.2.2 — `AppContext` Mixes Two Concerns
`AppContext` currently owns:
- `provisioning_info` — read-only identity (shared need)
- `storage: Storage<N>` — flash persistence (write by VCU + publisher)
- `active_bank` — OTA metadata (publisher only)

The `provisioning_info` is needed by **both** the VCU service (device identity for
CAN outbound frames like ICCID, tracker UID) and the publisher (auth credentials).
But `AppContext` is owned exclusively by the publisher loop.

**Recommendation:** Split `provisioning_info` into a `&'static ProvisionInfo`
reference stored in a `StaticCell`, so both loops can read it without ownership
transfer. This avoids having to clone it into `ControlContext`.

#### Issue A.2.3 — `SharedVehicleState` Should Not Include `battery_serial_buf`
The `battery_serial_buf: [u8; 21]` scratch buffer is a CAN frame reassembly detail
that should not leak into the shared state struct. It is an implementation artifact
of `can_logic/mod.rs`. If `SharedVehicleState` is ever serialised or compared, this
21-byte opaque buffer is a hazard.

**Recommendation:** Move `battery_serial_buf` into a local variable inside the
VCU service loop, passed by mutable reference into `handle_frame()`. Or keep it in
a `CanAssemblyState` struct local to `can_logic/` that is separate from
`SharedVehicleState`.

```rust
// Better:
struct CanAssemblyState {
    battery_serial_buf: [u8; 21],
    received_parts: u8,
}
// handle_frame now takes both:
pub fn handle_frame(frame: &CanFrame, state: &mut SharedVehicleState, asm: &mut CanAssemblyState)
```

#### Issue A.2.4 — Missing `scheduler.rs` in `telemetry/`
The publisher loop in `main.rs` is:
```rust
loop {
    publisher.publish(OperatingMode::Normal).await
}
```
The HF/LF state machine, `stationary_powered_since` timer, `HF_TRIGGER` signal, and
voltage monitoring all belong in `src/telemetry/scheduler.rs` (or
`src/telemetry/mode.rs`). Currently none of it exists, and the operating mode
is hardcoded as `Normal`.

**Recommendation:** Add `src/telemetry/scheduler.rs` as a new module that owns the
mode state machine. `publisher_loop` calls `scheduler.next_wake().await` to get the
next `(OperatingMode, Duration)` before each `publisher.publish()` call.

```
telemetry/
├── mod.rs
├── telemetry_context.rs
├── publisher.rs       ← one publish cycle
├── scheduler.rs  ✨   ← HF/LF/LowVoltage state machine
└── sms.rs
```

#### Issue A.2.5 — `GNSS` State Has No Home
The GPS fix (`LAST_GPS` in `mcu-firmware`) is referenced by:
- `immobilizer.rs` — speed check
- `publisher.rs` — GNSS characteristic publish
- `sms.rs` — GGPS command response

It does not exist in `edge-plus-controller` at all. There is no `SharedGnssState`.

**Recommendation:** Add `src/telemetry/gnss_state.rs`:
```rust
pub static LAST_GNSS: Mutex<CriticalSectionRawMutex, Option<SharedGnssState>> = Mutex::new(None);
```
Written by the GNSS processor task (telemetry side), read by both the publisher
and the immobilizer's `safe_to_immobilize()`. The immobilizer reads it via a
`&'static Mutex` reference — no cross-boundary ownership needed.

---

## Part B: Phase 1 Plan Review

### B.1 Critical Error — Toolchain Channel Mismatch ❌

This is the **most important finding in this entire review.**

**The plan says:**
> Add `xtensa-esp32s3-none-elf` to the existing `nightly-2026-02-15` toolchain.

**This is wrong.** `roam-edge-xl/rust-toolchain.toml` uses:
```toml
[toolchain]
channel = "esp"
```

`"esp"` is the **Espressif fork of the Rust compiler** distributed via
`espup`. It is a completely separate toolchain from nightly, maintained at
[github.com/esp-rs/rust](https://github.com/esp-rs/rust). It is the **only**
toolchain that supports `xtensa-esp32s3-none-elf` because Xtensa is not in
upstream LLVM.

**You cannot add `xtensa-esp32s3-none-elf` to the standard nightly toolchain.
The target does not exist there.** Attempting to do so will result in:
```
error[E0463]: can't find crate for `core`
note: the `xtensa-esp32s3-none-elf` target may not be installed
```

**Correct approach — two options:**

**Option A (Recommended): Per-port `rust-toolchain.toml`**
The `ports/esp32s3/` crate gets its own toolchain file:
```
ports/esp32s3/rust-toolchain.toml:
[toolchain]
channel = "esp"
```
The workspace root keeps `nightly-2026-02-15` for the `port-sim` and `port-stm32`
builds. The `esp` toolchain is only activated when you `cd` into the ESP32-S3 port
or explicitly target it.

**Option B: Split the binary into a separate crate**
Move the ESP32-S3 `main()` entry point into `ports/esp32s3/` as its own binary
crate (not just a library). This is the cleanest long-term approach because the
`esp` toolchain requires `build-std = ["core"]` (see below) which conflicts with the
STM32/nRF builds.

---

### B.2 Critical Error — `.cargo/config.toml` Is Completely Wrong ❌

**The current `.cargo/config.toml`:**
```toml
[build]
target = "thumbv7em-none-eabihf"   ← default target is nRF/STM32

[target.thumbv7em-none-eabihf]
runner = 'probe-rs run --chip nRF52840_xxAA'  ← nRF probe-rs runner
rustflags = [
    "-C", "linker=flip-link",
    "-C", "link-arg=-Tlink.x",      ← Cortex-M linker script
    "-C", "link-arg=--nmagic",
    "-C", "link-arg=-Tdefmt.x",
]
```

**The required config for ESP32-S3 (from `roam-edge-xl/.cargo/config.toml`):**
```toml
[build]
target = "xtensa-esp32s3-none-elf"

[target.xtensa-esp32s3-none-elf]
runner = "espflash flash --partition-table ./partition-table.csv --erase-parts otadata --monitor -L defmt"

[build]
rustflags = ["-C", "link-arg=-nostartfiles"]

[unstable]
build-std = ["core"]
```

**`build-std = ["core"]` is mandatory** — the `esp` toolchain does not ship a
precompiled `core` for Xtensa targets. It must be built from source every build.
Without this flag, the build will fail before reaching any user code.

**Phase 1 must update `.cargo/config.toml`** to add an `[target.xtensa-esp32s3-none-elf]`
section and the `[unstable] build-std` directive. The existing `thumbv7em` config
can stay alongside it.

---

### B.3 Critical Error — `embassy-executor` arch Feature Is Wrong ❌

**The plan says:**
```toml
port-esp32s3 = ["dep:ports_esp32s3", "embassy-executor/arch-xtensa"]
```

**This is wrong.** With `esp-hal-embassy`, the executor is set up by the
`#[esp_hal_embassy::main]` macro which handles its own executor initialisation.
The `embassy-executor/arch-xtensa` feature may not exist or may conflict.

Looking at `roam-edge-xl/Cargo.toml`:
```toml
embassy-executor = { version = "0.7.0", features = [
    "task-arena-size-12288",
    "defmt",
] }
```
No `arch-*` feature. `esp-hal-embassy` injects the executor arch automatically.

**Correct:** Remove `embassy-executor/arch-xtensa` from the feature. Let
`esp-hal-embassy` handle executor configuration entirely.

---

### B.4 Critical Error — `embassy-executor` Version Mismatch ❌

The workspace root `Cargo.toml` pins:
```toml
embassy-executor = { version = "0.5", features = ["nightly", "defmt"] }
embassy-time = { version = "0.3", ... }
embassy-sync = { version = "0.5", ... }
```

`roam-edge-xl` uses:
```toml
embassy-executor = { version = "0.7.0", ... }
embassy-time = { version = "0.4.0" }
embassy-sync = "0.7.0"
```

These are **incompatible**. The `esp` toolchain and `esp-hal 1.0.0-rc.0` require
embassy `0.7.x`. You cannot mix embassy `0.5` (used by `mcu-firmware`) with
`esp-hal 1.0.0-rc.0`.

**The entire workspace's embassy version must be upgraded to `0.7.x`** before the
ESP32-S3 port can be added. This is a larger breaking change than Phase 1 implies.
The nRF/STM32 side will also need to update, but since `mcu-firmware` is a
separate workspace it is unaffected.

---

### B.5 Issue — `ports/esp32s3/Cargo.toml` Edition Mismatch

`roam-edge-xl/Cargo.toml` uses:
```toml
edition = "2024"
```
`ports/esp32s3/Cargo.toml` uses:
```toml
edition = "2021"
```
The `esp` channel that supports `xtensa-esp32s3-none-elf` supports edition 2024.
Update to 2024 for consistency with `roam-edge-xl` and to access `async fn` in
traits without the `#![feature(impl_trait_in_assoc_type)]` nightly gate.

---

### B.6 Issue — Missing `partition-table.csv` and `espflash.toml`

`roam-edge-xl` has:
- `partition-table.csv` — flash partition layout (required by `espflash`)
- `espflash.toml` — flash chip configuration

These files are required by:
- The `runner` in `.cargo/config.toml` (`--partition-table ./partition-table.csv`)
- `esp-hal-ota` which reads the partition table at compile time

Phase 1 must copy these from `roam-edge-xl` (same PCB = same flash layout).

---

### B.7 Issue — STM32 Port `Cargo.toml` References Broken API

`ports/stm32/Cargo.toml` has no dependencies yet its `src/lib.rs` references
`bsp::HardwareProvider` which does not exist in `bsp/`. The workspace `cargo check`
will fail for this crate. The plan correctly identifies this but the proposed fix
(blank the file) may cause issues if the crate is in `workspace.members`.

**Better fix:** Keep the crate but replace `src/lib.rs` with a proper empty stub
that actually compiles against the current BSP API:
```rust
#![no_std]
// STM32 port — not implemented. Placeholder to keep the workspace member valid.
// Implement bsp::can::CanBus, bsp::io::VcuIo, bsp::comms::CellularModem here
// if STM32 support is needed in the future.
```
And update `ports/stm32/Cargo.toml` to only declare `bsp = { path = "../../bsp" }`.

---

### B.8 Oversight — `#![feature(impl_trait_in_assoc_type)]` Gate

`src/main.rs` line 56:
```rust
#![feature(impl_trait_in_assoc_type)]
```

This is a nightly-only feature used because `bsp/` traits return `impl Future` in
associated type positions. The `esp` toolchain (channel `"esp"`) does support
nightly features, but this must be confirmed. If edition 2024 is adopted (see B.5),
`impl Trait` in trait return types stabilises under RPITIT and this gate can be
removed.

---

### B.9 Recommendation — Add `[target.xtensa-esp32s3-none-elf]` Aliases to `.cargo/config.toml`

Mirror `roam-edge-xl`'s alias structure:
```toml
[alias]
build-esp = "build --target=xtensa-esp32s3-none-elf --release"
flash-esp  = "run   --target=xtensa-esp32s3-none-elf --release"
build-sim  = "build --features port-sim"
check-sim  = "check --features port-sim"
```
This makes the build commands ergonomic without needing to remember the full target
triple every time.

---

## Part C: Corrected Phase 1 Task List

The following replaces the plan's task list with corrections applied.

### Task 1 — `rust-toolchain.toml` (**Rewritten**)
Do **not** add `xtensa-esp32s3-none-elf` to the nightly toolchain.
Instead, create `ports/esp32s3/rust-toolchain.toml`:
```toml
[toolchain]
channel = "esp"
```
Leave the workspace root `rust-toolchain.toml` as-is for the sim/STM32 paths.

### Task 2 — `.cargo/config.toml` (**New — Was Missing from Plan**)
Add to `.cargo/config.toml`:
```toml
[target.xtensa-esp32s3-none-elf]
runner = "espflash flash --partition-table ./partition-table.csv --erase-parts otadata --monitor -L defmt"

[unstable]
build-std = ["core"]
```
Keep the existing `[target.thumbv7em-none-eabihf]` block.
Update `[build]` default target conditionally (or leave as `thumbv7em` and
always pass `--target` for ESP32-S3 builds).

### Task 3 — Upgrade Embassy Versions (**New — Was Missing from Plan**)
```toml
# In workspace root Cargo.toml:
embassy-executor = { version = "0.7.0", features = ["task-arena-size-12288", "defmt"] }
embassy-time = { version = "0.4.0", features = ["defmt", "defmt-timestamp-uptime"] }
embassy-sync = { version = "0.7.0", features = ["defmt"] }
embassy-futures = { version = "0.1.1", features = ["defmt"] }
```
This is a **breaking change** — check that all other workspace members
(`bsp`, `ports/sim`, `src/`) still compile after the upgrade.

### Task 4 — `ports/esp32s3/Cargo.toml` (**Corrected**)
```toml
[package]
name = "ports_esp32s3"
version = "0.1.0"
edition = "2024"          # ← was 2021

[dependencies]
bsp = { path = "../../bsp" }
defmt = "0.3.8"
esp-hal = { version = "1.0.0-rc.0", features = ["esp32s3", "defmt", "unstable"] }
esp-hal-embassy = { version = "0.9.0", features = ["esp32s3", "defmt"] }
esp-backtrace = { version = "0.15.1", features = ["esp32s3", "exception-handler", "defmt"] }
embedded-can = "0.4.1"
embassy-executor = { version = "0.7.0", features = ["task-arena-size-12288", "defmt"] }
embassy-time = { version = "0.4.0" }

[patch.crates-io]
esp-hal = { git = "https://github.com/technocreatives/esp-hal.git", branch = "1.0.0-rc.0" }
```

### Task 5 — Workspace Root Feature Flag (**Corrected**)
```toml
# Remove arch-xtensa — esp-hal-embassy handles executor setup:
port-esp32s3 = ["dep:ports_esp32s3"]   # ← no embassy-executor/arch-xtensa
```

### Task 6 — Copy `partition-table.csv` and `espflash.toml` (**New**)
Copy from `../roam-edge-xl/`:
- `partition-table.csv`
- `espflash.toml`

### Task 7 — `ports/esp32s3/src/lib.rs` — Add `esp_hal::init()` (Unchanged)
Same as original plan Task 4.

### Task 8 — Fix STM32 Port (**Clarified**)
Replace `ports/stm32/src/lib.rs` with an empty `#![no_std]` stub.
Update `ports/stm32/Cargo.toml` to only list `bsp` as a dependency.

---

## Part D: Summary Score

| Aspect | Original Plan | Corrected |
|--------|--------------|-----------|
| Toolchain channel (`"esp"` vs nightly) | ❌ Wrong | ✅ Fixed |
| `.cargo/config.toml` update | ❌ Missing | ✅ Added |
| `build-std = ["core"]` | ❌ Missing | ✅ Added |
| Embassy version upgrade to 0.7.x | ❌ Missing | ✅ Added |
| `embassy-executor/arch-xtensa` feature | ❌ Wrong | ✅ Removed |
| `partition-table.csv` copy | ❌ Missing | ✅ Added |
| `ports/esp32s3` edition 2021→2024 | ❌ Missing | ✅ Added |
| STM32 port fix | ✅ Correct | ✅ Clarified |
| Architecture `control/`↔`telemetry/` split | ✅ Excellent | — |
| `PENDING_LOCK_REQUEST` cross-boundary | ⚠️ Noted | Recommendation added |
| `battery_serial_buf` in SharedVehicleState | ⚠️ Not noted | Recommendation added |
| Missing `scheduler.rs` | ⚠️ Noted | Recommendation added |
| Missing `SharedGnssState` | ⚠️ Noted | Recommendation added |
