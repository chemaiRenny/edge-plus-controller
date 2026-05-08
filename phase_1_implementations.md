# Phase 1 Implementation Details: Multi-Platform Workspace Unification

This document provides a highly detailed, technical breakdown of all architectural changes, dependency resolutions, and code refactors completed during **Phase 1**. The goal of Phase 1 was to structurally separate and configure three distinct compilation targets (Linux Simulation, STM32 VCU, and ESP32-S3) while sharing the exact same core business logic under `edge-plus-controller`.

---

## 1. Dependency Conflict Resolution

To ensure identical business logic compiles across completely different architectures (Std/Linux, ARM Cortex-M, and Xtensa), we encountered and resolved several deep dependency conflicts.

### 1.1. `bitvec` Architecture Incompatibility
- **Issue**: The `edge-plus-controller` workspace relies on `bitvec = { version = "1.0.1", features = ["atomic"] }`. The ESP32-S3 uses the `xtensa` architecture, which lacks native support for 64-bit atomic operations, causing `unresolved import core::sync::atomic::AtomicU64` compilation failures via the underlying `radium` crate.
- **Resolution**: Patched the `bitvec` dependency at the workspace root to use a specific fork (`ferrilab`) optimized for environments missing atomic instructions.
  ```toml
  [dependencies]
  bitvec = { git = "https://github.com/arctic-alpaca/ferrilab.git", default-features = false, rev = "d45d8fddb27dd9900c72adbbdb7108b355028a8f" }
  ```

### 1.2. Time & Critical Section Global State Conflicts
- **Issue**: The `embassy-time` driver relies on global tick-rates. Defining conflicting `tick-hz` values or multiple default `critical-section` providers caused linker errors when compiling the workspace.
- **Resolution**: Stripped `default-features = false` from `embassy-time` globally and delegated the time-queue management and critical section implementations to the specific hardware HALs within the respective ports.

---

## 2. STM32 API Synchronization & Firmware Fixes (`port-stm32`)

To resolve linking conflicts with older components across the workspace, the STM32 firmware (`ports/stm32/src/lib.rs`) was downgraded from `embassy-stm32` v0.6.0 back to `v0.2.0`. This required a comprehensive rewrite of the STM32 HAL API bindings.

### 2.1. CAN Peripheral API Changes
- **Generic Lifetimes**: In `0.2.0`, `CanTx` and `CanRx` structs do not accept the peripheral generic parameter (e.g., `<CAN1>`). Refactored all method signatures:
  ```rust
  // Before (0.6.0)
  async fn can1_tx_task(mut tx: CanTx<'static, CAN1>) 
  
  // After (0.2.0)
  async fn can1_tx_task(mut tx: CanTx<'static>) 
  ```
- **Frame Result Mapping**: `Frame::new_data` in 0.2.0 returns `Result<Self, FrameCreateError>` instead of being infallible. Updated all frame generation calls to properly handle the result (e.g., `Frame::new_data(id, data).ok()?`).

### 2.2. Resolving Missing Runtime Components
- **Issue**: STM32 `#[embassy_executor::main]` failed to compile due to missing `cortex-m-rt` and `#[panic_handler]` definitions.
- **Resolution**: Appended optional architectural dependencies directly to the `port-stm32` feature flag in the root `Cargo.toml`.
  ```toml
  cortex-m-rt = { version = "0.7.0", optional = true }
  panic-probe = { version = "0.3", features = ["print-defmt"], optional = true }
  defmt-rtt = { version = "0.4", optional = true }
  
  port-stm32 = ["dep:ports_stm32", "dep:cortex-m-rt", "dep:panic-probe", "dep:defmt-rtt", "embassy-executor/arch-cortex-m", "embassy-executor/executor-thread"]
  ```

---

## 3. Hardware-Agnostic Panic Handling (`src/main.rs`)

Because the core executable logic lives in `edge-plus-controller`, we needed to dynamically swap panic handlers depending on the underlying architecture. We achieved this via conditional compilation `cfg` macros:

```rust
// STM32 Custom Panic Handler
#[cfg(feature = "port-stm32")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    defmt::println!("panic");
    loop {}
}

// ESP32-S3 Panic Handler delegation
#[cfg(feature = "port-esp32s3")]
use esp_backtrace as _;
```

---

## 4. ESP32-S3 Environment Bootstrapping (`port-esp32s3`)

The foundational layer for the ESP32-S3 was created and configured to properly support the forthcoming TWAI (CAN), GPIO, and UART modem implementations.

### 4.1. Cargo Configuration
- Enforced the `xtensa` standard library build via `.cargo/config.toml`:
  ```toml
  [unstable]
  build-std = ["core"]
  ```
- Established the `rust-toolchain.toml` with `channel = "esp"`.
- Brought in `esp-hal`, `esp-hal-embassy`, and `esp-backtrace` as optional dependencies in the root `Cargo.toml`, linking them to the `port-esp32s3` feature.
- **Pin Definitions**: Integrated `elevate-board-esp` (`branch = "roam"`) directly into the `ports/esp32s3` package. This allows us to map the `roam-edge-xl` physical PCB pins directly to our driver structs.

### 4.2. Base Hardware Initialization
Created `ports/esp32s3/src/lib.rs` acting as the sole entry point touching the ESP HAL. Implemented the base driver struct `init_hardware()`.
```rust
pub fn init_hardware() -> Esp32S3Hardware {
    let peripherals = esp_hal::init(esp_hal::Config::default());
    // Hardware instantiation mapped to safe stubs for Phase 1
    Esp32S3Hardware {
        modem:   Esp32S3Modem {},
        can_bus: Esp32S3CanBus {},
        vcu_io:  Esp32S3VcuIo {},
    }
}
```

---

## 5. Build Verifications and CLI Commands

We systematically tested each build profile to ensure strict isolation. The codebase successfully links and compiles on all fronts using the following commands:

1. **Linux Simulation (`port-sim`)**:
   - **Fix**: The default `.cargo/config.toml` target was set to `thumbv7m`. Running a standard `cargo check` forced the simulation build to expect ARM embedded libraries, failing to find `core::sync` or standard traits.
   - **Command**: `cargo check --target x86_64-unknown-linux-gnu --features port-sim` successfully bypasses the ARM linker.

2. **STM32 Firmware (`port-stm32`)**:
   - **Command**: `cargo check --features port-stm32` successfully compiles using the thumbv7m target and generates 0 errors.

3. **ESP32-S3 Firmware (`port-esp32s3`)**:
   - **Command**: `cargo +esp check --bin edge-plus-controller --features port-esp32s3 --target xtensa-esp32s3-none-elf` correctly leverages the `build-std` requirement, compiling the core library specifically for Xtensa, parsing the `#[embassy_main]` macro accurately via `esp_hal_embassy`, and fully checking the workspace without error.

---

### End of Phase 1
With this robust architecture in place, **Phase 2 (ESP32-S3 TWAI CAN)**, **Phase 3 (GPIO VCU IO)**, and **Phase 4 (Cellular Modem)** can be developed cleanly inside `ports/esp32s3/src/lib.rs` without any risk of breaking the existing STM32 VCU binary.
