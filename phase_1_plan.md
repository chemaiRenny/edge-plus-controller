# Phase 1 — Make It Build for ESP32-S3 (No-Op Stubs)

> **Goal:** The project compiles and links for the `xtensa-esp32s3-none-elf` target
> without any functional hardware code. Every peripheral method stays a stub.
> A successful `cargo build` is the only acceptance criterion for this phase.

---

## Context

`edge-plus-controller` currently compiles only for:
- `--features port-sim` (Linux, std)
- `thumbv7em-none-eabihf` (STM32/nRF toolchain — wrong target for ESP32-S3)

The `ports/esp32s3` crate has **no HAL dependencies** and all structs have empty
fields. The Xtensa toolchain target is not declared. This phase fixes both.

Reference project: `../roam-edge-xl` — uses the same PCB, same SoC, same HAL
versions. All dependency versions and toolchain settings should be taken from there.

---

## Task 1 — Update `rust-toolchain.toml`

**File:** `rust-toolchain.toml` (workspace root)

**Current:**
```toml
[toolchain]
channel = "nightly-2026-02-15"
components = ["rust-src", "llvm-tools-preview", "clippy", "rustfmt"]
targets = ["thumbv7em-none-eabihf"]
```

**Required change:** Add the Xtensa target.

```toml
[toolchain]
channel = "nightly-2026-02-15"
components = ["rust-src", "llvm-tools-preview", "clippy", "rustfmt"]
targets = ["thumbv7em-none-eabihf", "xtensa-esp32s3-none-elf"]
```

> **Note:** Check whether `roam-edge-xl/rust-toolchain.toml` uses a different
> nightly channel. If the two channels differ, the ESP32-S3 port may need its own
> `rust-toolchain.toml` inside `ports/esp32s3/`. Confirm before merging.

---

## Task 2 — Add HAL Dependencies to `ports/esp32s3/Cargo.toml`

**File:** `ports/esp32s3/Cargo.toml`

**Current:**
```toml
[package]
name = "ports_esp32s3"
version = "0.1.0"
edition = "2021"

[dependencies]
bsp = { path = "../../bsp" }
```

**Required:** Add ESP32-S3 HAL crates. Exact versions must match `roam-edge-xl/Cargo.toml`.

```toml
[package]
name = "ports_esp32s3"
version = "0.1.0"
edition = "2021"

[dependencies]
bsp = { path = "../../bsp" }

# ── ESP32-S3 HAL ─────────────────────────────────────────────────────────────
esp-hal = { version = "1.0.0-rc.0", features = ["esp32s3", "defmt", "unstable"] }
esp-hal-embassy = { version = "0.9.0", features = ["esp32s3", "defmt"] }
esp-backtrace = { version = "0.15.1", features = [
    "esp32s3",
    "exception-handler",
    "defmt",
] }
embedded-can = "0.4.1"
defmt = "0.3.8"
embassy-executor = { version = "0.7.0", features = ["defmt"] }
embassy-time = { version = "0.4.0" }

# ── Forked esp-hal patch (same as roam-edge-xl) ───────────────────────────────
[patch.crates-io]
esp-hal = { git = "https://github.com/technocreatives/esp-hal.git", branch = "1.0.0-rc.0" }
```

> **Note:** The `[patch.crates-io]` block must also appear in the **workspace root**
> `Cargo.toml` (or be deduplicated there) since Cargo only accepts patches at the
> workspace root for workspace members. Move the patch there if it causes a conflict.

---

## Task 3 — Update Workspace Root `Cargo.toml`

**File:** `Cargo.toml` (workspace root)

Changes needed:

1. Add the Cargo feature for the esp32s3 port to pass embassy executor arch:
   ```toml
   [features]
   port-esp32s3 = ["dep:ports_esp32s3", "embassy-executor/arch-xtensa"]
   ```
   Currently it reads:
   ```toml
   port-esp32s3 = ["dep:ports_esp32s3"]
   ```
   The `arch-xtensa` feature is what tells `embassy-executor` to use the Xtensa
   interrupt-based executor instead of the Cortex-M one.

2. Add the `[patch.crates-io]` for the forked `esp-hal` (if not handled in the
   port's own `Cargo.toml`):
   ```toml
   [patch.crates-io]
   esp-hal = { git = "https://github.com/technocreatives/esp-hal.git", branch = "1.0.0-rc.0" }
   ```

---

## Task 4 — Implement `init_hardware()` with Real HAL Init

**File:** `ports/esp32s3/src/lib.rs`

The `init_hardware()` function must call the HAL init so the Xtensa runtime is
correctly configured, even though all peripherals are still stubs.

**Minimum required change:**

```rust
pub fn init_hardware() -> Esp32S3Hardware {
    // Initialise the HAL. This configures clocks, enables the interrupt
    // controller, and returns the peripheral singleton. We take it here
    // but do not yet distribute handles to individual peripherals.
    let _peripherals = esp_hal::init(esp_hal::Config::default());

    // TODO: extract TWAI0, UART1, GPIO handles from `_peripherals` in Phase 2.

    Esp32S3Hardware {
        modem: Esp32S3Modem {},
        can_bus: Esp32S3CanBus {},
        vcu_io: Esp32S3VcuIo {},
    }
}
```

The `#[esp_hal_embassy::main]` macro (used in `src/main.rs`) requires that
`esp_hal::init()` is called before any embassy API is used. This single call
satisfies that requirement.

---

## Task 5 — Fix `src/main.rs` ESP32-S3 Entry Point Import

**File:** `src/main.rs`

The current import:
```rust
#[cfg(feature = "port-esp32s3")]
use esp_hal_embassy::main as embassy_main;
```

This re-exports `esp_hal_embassy::main`. Confirm the correct macro path for the
version of `esp-hal-embassy` chosen in Task 2. In `roam-edge-xl` this pattern is
used identically — cross-check if it still applies to `0.9.0`.

---

## Task 6 — Fix STM32 Port Compile Error (Unblock Workspace Check)

**File:** `ports/stm32/src/lib.rs`

This file uses a stale BSP API (`HardwareProvider` trait, `send(&self, _f: &[u8])`)
that does not exist in the current `bsp/` crate. It will cause `cargo check`
failures for the whole workspace.

**Quickest fix:** Replace the entire file with a minimal stub that compiles:

```rust
#![no_std]
// STM32 port — placeholder. Not a current build target.
// Will be implemented if STM32 hardware support is needed in the future.
```

And update `ports/stm32/Cargo.toml` to remove any broken deps.

---

## Acceptance Criteria

- [ ] `cargo check --features port-sim` passes (regression — must still work).
- [ ] `cargo build --features port-esp32s3 --target xtensa-esp32s3-none-elf --release` compiles and links without errors.
- [ ] No `unsafe` code introduced in this phase.
- [ ] No functional behaviour changes — all hardware methods remain stubs.

---

## Files Changed in This Phase

| File | Change |
|------|--------|
| `rust-toolchain.toml` | Add `xtensa-esp32s3-none-elf` target |
| `Cargo.toml` (root) | Add `arch-xtensa` to `port-esp32s3` feature; add `[patch.crates-io]` |
| `ports/esp32s3/Cargo.toml` | Add all ESP32-S3 HAL dependencies |
| `ports/esp32s3/src/lib.rs` | Add `esp_hal::init()` call in `init_hardware()` |
| `ports/stm32/src/lib.rs` | Replace broken stale API with empty stub |
| `ports/stm32/Cargo.toml` | Remove broken dependencies if any |

---

## What Is Explicitly Out of Scope for Phase 1

- Wiring any real peripheral (TWAI, UART, GPIO) — Phase 2+
- Modem driver integration — Phase 4
- Flash / NVS / AppContext — Phase 5
- Calling `start_business_logic()` — Phase 5
- Any functional testing on hardware — Phase 2+
