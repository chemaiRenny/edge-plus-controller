# Edge Plus Controller — Architecture

> **Status:** Active development. The core and ports are scaffolded; hardware
> bindings for the ESP32-S3 peripherals (TWAI, UART modem, GPIO) are the
> immediate next task.

---

## 1. Overview

`edge-plus-controller` is a unified async Rust firmware that combines:

- The **MCU role** — previously `mcu-firmware` running on an nRF52840 — which
  manages cloud telemetry via a cellular modem.
- The **VCU role** — previously `vcu-firmware` running on an STM32 — which
  ingests CAN frames from the motor controller and BMS and controls the
  immobilizer relay.

Both roles now run on a single **ESP32-S3**, sharing an async executor and
communicating through in-memory primitives (`embassy_sync::watch`) instead of
a physical serial IMC bus.

---

## 2. Workspace Layout

```
edge-plus-controller/
├── bsp/                  # Board Support Package — abstract hardware traits
│   └── src/
│       ├── lib.rs        # Module declarations + crate-level docs
│       ├── can.rs        # CanBus trait + CanFrame type
│       ├── io.rs         # VcuIo trait (ignition, tamper, immobilizer)
│       └── comms.rs      # CellularModem trait
│
├── ports/
│   ├── esp32s3/          # Production: ESP32-S3 via esp-hal
│   │   └── src/lib.rs
│   └── sim/              # Simulation: Linux mock implementations
│       └── src/lib.rs
│
└── src/                  # Core application business logic
    ├── main.rs           # Entry point + start_business_logic()
    ├── app_context.rs    # AppContext (OTA, Storage, Provisioning)
    ├── application_data.rs  # ApplicationData, SharedVehicleState
    ├── telemetry/
    │   ├── mod.rs
    │   ├── telemetry_context.rs  # TelemetryContext (Modem, URL)
    │   ├── publisher.rs          # Cloud publish state machine
    │   └── sms.rs                # SMS alert handler
    └── control/
        ├── mod.rs
        ├── control_context.rs    # ControlContext (CanBus, VcuIo)
        ├── vcu_service.rs        # CAN ingestion + IO polling loop
        ├── immobilizer.rs        # Safe-to-lock logic + relay actuation
        └── can_logic/
            ├── mod.rs            # handle_frame() — pure CAN parser
            ├── messages.rs       # Generated DBC message types
            └── conversions.rs    # message → characteristic conversions
```

---

## 3. Core Design Principles

### 3.1 Ports & Adapters ("Hexagonal Architecture")

The `src/` directory never imports any HAL crate. It only ever calls trait
methods defined in `bsp/`. Concrete hardware drivers live exclusively in
`ports/`, making the core logic fully unit-testable on a laptop.

```
 ┌────────────────────────────┐
 │   src/ (Core Application)  │
 │   Uses only bsp:: traits   │
 └────────────┬───────────────┘
              │ trait objects / generics
 ┌────────────▼───────────────┐
 │   bsp/ (Abstract Interface)│
 └───┬───────────────────┬────┘
     │                   │
 ┌───▼──────┐       ┌────▼─────────┐
 │ ports/   │       │ ports/       │
 │ esp32s3  │       │ sim          │
 └──────────┘       └──────────────┘
```

### 3.2 No Dynamic Dispatch

We use **static generics**, not `dyn Trait`. This means zero vtable overhead at
runtime and the compiler can inline and optimise the entire call chain from
business logic down through the port to the hardware register.

`start_business_logic` is generic over `M, C, I, P, SPI`. The monomorphisation
happens once per build, producing a single, fully-optimised binary.

### 3.3 In-Memory State (Replacing IMC)

The old architecture required a physical **UART link** between the MCU and the
VCU. The Publisher sent `Request::PublishStart` over serial, waited for
`PublishResponse` frames, and timed out if the VCU was busy.

The new architecture uses an **`embassy_sync::Watch`** — a lock-free, MPSC
primitive where the writer (VCU service) always stores the latest value and
the reader (Publisher) always reads the latest value. There is no queue, no
waiting, and no UART interrupt handler.

```
Old:
  MCU ──(UART, 115200 baud, IMC framing)──> VCU
  VCU ──(UART response)──────────────────> MCU

New:
  VcuService ──> Watch<SharedVehicleState> ──> Publisher
                (same chip, same executor, zero-copy read)
```

### 3.4 Domain Contexts

Resources are grouped into typed contexts and passed by value into each service.
This enforces **exclusive ownership** at compile time — no runtime Mutex needed
for the modem or the CAN bus.

| Context             | Owner           | Contents                              |
|---------------------|-----------------|---------------------------------------|
| `AppContext`        | `publisher_loop`| OTA handler, flash storage, provisioning |
| `TelemetryContext`  | `publisher_loop`| Modem, cloud URL                      |
| `ControlContext`    | `vcu_loop`      | CAN bus, VCU IO pins                  |

---

## 4. Execution Model

Both services run inside a **single embassy task** via `embassy_futures::join`.
This is intentional — `#[embassy_executor::task]` does not accept generic type
parameters, and we need generics to remain free of dynamic dispatch.

```
main()
  │
  └─ start_business_logic(telemetry_ctx, control_ctx, app_ctx)
       │
       ├─ vcu_loop  (owns ControlContext)
       │    ├── receive CAN frame
       │    ├── parse → SharedVehicleState
       │    ├── poll IO pins → SharedVehicleState
       │    └── Watch::send(state)
       │
       └─ publisher_loop  (owns TelemetryContext + AppContext)
            ├── Watch::receive() → SharedVehicleState
            ├── collect GNSS, CoreVitals, Odometer
            ├── serialise payload
            └── send to Elevate Cloud
```

---

## 5. Build Targets

```sh
# Compile for Linux simulation (no hardware needed)
cargo check --features port-sim

# Compile for ESP32-S3 (requires xtensa toolchain)
cargo build --features port-esp32s3 --target xtensa-esp32s3-none-elf --release
```

---

## 6. Adding a New Port

1. Create `ports/my-platform/` with a `Cargo.toml` and `src/lib.rs`.
2. Add `my-platform = { path = "ports/my-platform", optional = true }` to the
   workspace root `Cargo.toml` under `[dependencies]`.
3. Add `port-my-platform = ["dep:my-platform", ...]` to `[features]`.
4. Implement `bsp::can::CanBus`, `bsp::io::VcuIo`, `bsp::comms::CellularModem`.
5. Export an `init_hardware()` function returning your hardware bundle.
6. Add a `#[cfg(feature = "port-my-platform")] async fn main(...)` block in
   `src/main.rs` mirroring the existing pattern.

---

## 7. Contributing

- **Naming**: Trait implementations should be named `<Platform><Peripheral>`,
  e.g. `Esp32S3CanBus`, `SimModem`.
- **Error handling**: Use `defmt::warn!` / `defmt::error!` for recoverable
  errors. Never panic in a loop — log and continue.
- **Documentation**: Every public item must have a doc comment (`///`). Module
  files must have an inner doc comment (`//!`) describing the module's purpose.
- **TODOs**: Mark unimplemented hardware bindings with `// TODO:` and a one-line
  description of what needs to be done.
