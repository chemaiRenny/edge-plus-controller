# Firmware Development Rules — `edge-plus-controller`

Mandatory rules for all firmware code in this project. Written for **Rust + Embassy async on ESP32-S3**,
with secondary targets STM32F105RB and Linux simulation.

Violations should be caught in code review and `cargo clippy`.

---

## 1. Architecture Discipline (Hexagonal / Ports & Adapters)

**`src/` never imports `ports/` or any HAL crate. `bsp/` never imports either.**

- `bsp/` — trait definitions only. `#![no_std]`, no HAL, no embassy imports beyond `core::future::Future`.
- `src/` — pure business logic. Only calls BSP traits. No `use esp_hal::*`, no `use embassy_stm32::*`.
- `ports/` — concrete HAL implementations. Never imported by `src/` or `bsp/`.
- Within `src/`: `src/control/` must not import `src/telemetry/` and vice versa.
  Cross-domain communication goes through `PubSubChannel` or static `Mutex` only.

**CI enforcement:**

```bash
# No HAL imports in src/ or bsp/
grep -r "esp_hal\|embassy_stm32\|embassy_rp" src/ bsp/ && exit 1
# No telemetry imports in control/
grep -r "use crate::telemetry" src/control/ && exit 1
# No dyn Trait
grep -rn "dyn " src/ bsp/ && exit 1
```

**Why:** If `src/` imports a HAL, the business logic can no longer compile on Linux for unit testing,
and is coupled to one platform forever. The hexagonal boundary is what makes this project testable.

---

## 2. Async Discipline — No Blocking Code

**Never busy-wait. All I/O must suspend via `.await`.**

- No `cortex_m::asm::delay()`, no spin loops polling a hardware register.
- No `loop {}` without a `.await` point inside — this starves other tasks in the executor.
- No `embassy_futures::block_on()` inside an async context.
- No `std::thread::sleep()` anywhere (it doesn't exist in `no_std`, but don't reach for it in the sim port either).
- Timer delays: `embassy_time::Timer::after(Duration::from_millis(x)).await`.
- Waiting for hardware ready: use an async channel or interrupt-driven signal, not a polling loop.

**The one allowed exception:** OTA firmware write is sequential by design and may use blocking flash APIs
internally inside `ports/` — never in `src/`.

**Why:** Embassy's cooperative scheduler requires every task to yield via `.await`. A blocking loop
starves CAN reception, modem reads, and the watchdog feed simultaneously.

---

## 3. Memory Discipline — No Dynamic Allocation

**No `Box`, `Vec`, `String`, `HashMap`, or any heap allocator in `bsp/` or `src/`.**

- Use `heapless::Vec`, `heapless::String<N>`, `heapless::FnvIndexMap` for collections.
- Use `StaticCell<T>` for one-time initialized statics (embassy channels, executors, hardware structs).
- Use stack allocation for temporaries with known bounds.
- `ports/` may use allocators only if the HAL strictly requires it and the allocation is bounded and one-time.

**Declaring static state:**

```rust
// Correct
static STATE_CHANNEL: StaticCell<PubSubChannel<...>> = StaticCell::new();
let channel = STATE_CHANNEL.init(PubSubChannel::new());

// Wrong
let channel = Box::new(PubSubChannel::new());
```

**Why:** Dynamic allocation causes fragmentation and non-deterministic timing. On embedded targets
with limited RAM, a single unbounded allocation causes eventual OOM with no recovery.

---

## 4. Error Handling — No Bare `unwrap()`

**Production code (everything outside `#[cfg(test)]`) must not call `.unwrap()`.**

- Propagate errors up with `?`. Design functions to return `Result<T, E>`.
- For operations that are genuinely infallible by design (e.g., `StaticCell::init()` called once at startup):
  use `.expect("invariant: called once during init")` — the message must state the invariant.
- For `Option`/`Result` that should never be `None`/`Err` in correct firmware:
  use `defmt::unwrap!(value)` — it logs the file and line before panicking, which aids post-mortem.
- In `#[cfg(test)]` code: `.unwrap()` is acceptable.

**Hierarchy:**

```
Can fail at runtime → propagate with ?
Truly infallible (design invariant) → defmt::unwrap!() or .expect("reason")
Should-never-happen assertion → defmt::assert!(cond, "reason") or defmt::panic!("reason")
```

**Why:** A bare `.unwrap()` that fires in production produces a panic with no context. `defmt::unwrap!()`
gives file, line, and the defmt log buffer — the difference between a 5-minute fix and a multi-hour debug.

---

## 5. Safety — `unsafe` and `static mut`

**`unsafe` is banned in `src/` and `bsp/`. It is permitted in `ports/` only at the HAL boundary.**

- Every `unsafe` block in `ports/` must have a comment explaining the invariant that makes it sound.
- **`static mut` is banned everywhere.** Use `StaticCell<Mutex<CriticalSectionRawMutex, T>>` instead.
- Cross-task shared state: `PubSubChannel` (publisher → subscriber) or `Mutex<CriticalSectionRawMutex, T>` (read-write from multiple contexts).
- The only permitted cross-boundary static: `PENDING_LOCK_REQUEST: Mutex<CriticalSectionRawMutex, Option<bool>>` — this is the acknowledged signal from the publisher to the immobilizer.

**Why:** `static mut` in embedded Rust is undefined behaviour the moment two interrupt contexts touch the
same address. `CriticalSectionRawMutex` is the correct primitive on single-core embedded targets.

---

## 6. No `dyn Trait`

**All generics are static (monomorphized). No trait objects.**

```rust
// Correct
pub async fn start_business_logic<M: CellularModem, C: CanBus, I: VcuIo>(...)

// Wrong
pub async fn start_business_logic(modem: &mut dyn CellularModem, ...)
```

`#[embassy_executor::task]` does not accept generic parameters — therefore all embassy tasks
that need generic hardware must be spawned from within a monomorphized wrapper, not defined as
generic tasks themselves.

**Why:** Zero vtable overhead. `dyn Trait` in embedded means an indirect call on every trait method,
which defeats inlining and can be significant in a tight CAN frame processing loop.

---

## 7. ISR and Interrupt Discipline

**ISR handlers do one thing: post to a channel or set a flag. Nothing else.**

- No computation, no logging, no allocation in interrupt context.
- No `defmt::info!()` in ISR (defmt may use a lock that's already held).
- The embassy TWAI/GPIO interrupt handlers: read the hardware register, push to a static `Channel`. That's it.
- For tamper and ignition GPIO signals: use edge-triggered interrupts with latching (set a flag in the ISR;
  the flag is cleared only by the application after it has processed the event). This prevents the polling-gap
  bug where a transient 1ms tamper pulse is missed while `vcu_service` is awaiting a CAN frame.

**Pattern:**

```rust
// ISR (in ports/)
fn gpio_irq() {
    // acknowledge, read pin, push to channel — return
    TAMPER_CHANNEL.try_send(TamperEvent).ok();
}

// Application (in src/)
let event = TAMPER_CHANNEL.receive().await;
```

**Why:** Long ISRs increase latency for every other interrupt. On a system sampling CAN at 500kbit/s,
a slow ISR causes frame drops.

---

## 8. PubSubChannel Semantics

**The `VcuService → Publisher` channel uses `publish_immediate` (capacity = 1, drop-oldest).**

- This means `Publisher` always reads the *freshest* `SharedVehicleState`, never a stale snapshot.
- It also means intermediate states may be dropped if the publisher is slow. This is intentional —
  the publisher reports current state, not a history.
- Do not increase channel capacity hoping to "buffer" intermediate states. If you need delivery
  guarantees, use a separate bounded `Channel<T, N>` for specific events (e.g., lock requests).
- `PENDING_LOCK_REQUEST` is the correct pattern for events that must not be dropped.

**Why:** A capacity-1 channel with `publish_immediate` gives always-fresh semantics at zero cost.
Increasing capacity without rethinking the consumer logic leads to stale telemetry reports.

---

## 9. Domain Ownership — Who Writes What

**Storage writes always happen on the publisher/`AppContext` side.**

- `AppContext` owns `Storage` (`AppStorage` trait). Only `publisher_loop` has access to it.
- `check_for_immobilize_request` must not take `Storage` as a parameter. If it needs to persist
  `lock_status`, it signals the publisher via `PENDING_LOCK_REQUEST`; the publisher writes to flash.
- VCU service (`ControlContext`) reads `SharedVehicleState` from the channel and writes back via
  `publish_immediate`. It never touches flash.

**Why:** Giving `ControlContext` access to `AppContext` breaks the ownership model and requires
shared mutable access to flash from two async contexts — which is either a deadlock or a race.

---

## 10. Watchdog Discipline

**The hardware watchdog (TWDT on ESP32-S3) must be fed on every iteration of the main join loop.**

- `Lifecycle::watchdog_feed()` must be called in `start_business_logic()` before or after each
  `publisher_loop` wake-up, and must not be skipped if the publisher is waiting on a modem call.
- If the modem operation can take longer than the watchdog timeout, either extend the timeout or
  feed the watchdog inside the modem driver (in `ports/esp32s3/`).
- STM32 and sim builds must compile with a `NullLifecycle` stub that is a no-op.
- A watchdog that is never fed is useless. A watchdog fed unconditionally inside a tight loop
  without a timeout defeats the purpose.

**Why:** If the publisher hangs waiting for a modem response (which happens), the watchdog is the
only thing that recovers the device. Not feeding it makes the whole system non-recoverable.

---

## 11. Hardware Constraints — Verify Before Implementing

These are unresolved hardware questions. **Do not implement the affected phase until the constraint is confirmed.**

### 11.1 Single TWAI vs Dual CAN (must resolve before Phase 2)

The STM32 port uses two CAN buses:
- CAN1 at 500 kbit/s — motor controller (VCU messages, DBC frames)
- CAN2 at 250 kbit/s — BMS (raw extended-ID frames)

**ESP32-S3 has one TWAI peripheral.** Options:
- Both buses are wired to the same speed on the roam-edge-xl PCB → single TWAI works.
- External CAN bus switch or bridge → needs driver.
- PCB re-design with two transceivers at the same baud → BMS firmware change required.

Check `../roam-edge-xl/` board schematics and `elevate-board-esp::boards::a4c` pin definitions
before writing any Phase 2 code. Getting this wrong means the BMS and motor controller cannot
coexist on the same bus.

### 11.2 NVS Provisioning Format (must resolve before Phase 5)

Phase 5 replaces `ProvisionInfo::from_uicr()` (nRF UICR) with an ESP32 NVS read.
Before implementing:
- Confirm the NVS namespace and key names used by roam-edge-xl factory tooling.
- Confirm the data format for each field (IMEI, ICCID, device serial).
- Confirm whether provisioning is written at factory flash time or pushed over-the-air.

Getting this wrong means production devices cannot provision themselves.

### 11.3 Voltage Monitor Polling Location (must resolve before Phase 10)

`Scheduler` uses `BatteryMonitor::external_voltage()` to detect `LowVoltage` mode, but there is
no task that calls it. Before implementing Phase 10:
- Decide whether voltage is polled inside the scheduler loop (simplest) or driven by an ADC-ready interrupt.
- Add the polling call explicitly to the execution model diagram in `architecture.md`.

---

## 12. Testing

**Tests must be written alongside each phase, not deferred to Phase 13.**

- The standard unit test target is `cargo test --features port-sim` (host Linux, `x86_64`).
  The sim port provides `SimCanBus`, `SimVcuIo`, `SimModem` — use them directly in tests.
- Pure functions with no HAL dependencies (e.g., `handle_frame()` in `can_logic/mod.rs`,
  `parse_cclk_timestamp()` in `publisher.rs`) must have inline `#[cfg(test)]` tests in the same file.
- Each new BSP trait implementation in `ports/` should have at least one integration test
  that exercises the happy path via the sim backend.
- Test the failure path: malformed CAN frames, modem registration timeout, storage write error.
- **Never** mark a phase complete if `cargo test --features port-sim` fails.

**Acceptance gate for every phase:**

```bash
cargo test --features port-sim            # all unit tests pass
cargo check --features port-stm32        # STM32 still compiles
cargo +esp check --bin edge-plus-controller \
  --features port-esp32s3 \
  --target xtensa-esp32s3-none-elf       # ESP32-S3 still compiles
```

---

## 13. Code Style

**Formatting:** `rustfmt` enforced. Run `cargo fmt` before committing.
Config lives in `rustfmt.toml` at the workspace root if non-default settings are needed.

**Type inference:** Idiomatic Rust type inference is fine. Explicit type annotations are required
only at public API boundaries: function signatures, struct field declarations, trait implementations.

**Documentation:** Public traits in `bsp/` and public structs in `src/` must have `///` doc comments
describing intent (not what the code does). Private helpers do not need comments unless the why is
non-obvious.

**`#[allow(...)]`:** Never add `#[allow(dead_code)]`, `#[allow(unused)]`, or `#[allow(clippy::...)]`
to production code. Stub implementations during development may have a `// TODO: Phase N` comment
but must not suppress warnings long-term.

**`clippy`:** `cargo clippy --features port-sim -- -D warnings` must pass. No warnings suppressed
without a tracked reason.

---

## 14. Complexity Management

- A function does one thing. If you need a comment to say what it does, split it.
- Solve the specific problem, not the general case. No speculative abstraction.
- If you write 200 lines and it could be 50, rewrite it.
- No `match` arms that are identical except for type parameters — use a generic helper.
- No nested `match` deeper than two levels — extract inner match to a named function.

---

## Quick Checklist for Code Review

```
[ ] No blocking code — every wait is .await
[ ] No Box/Vec/String — heapless or stack only
[ ] No bare .unwrap() — defmt::unwrap!() or .expect("invariant")
[ ] No unsafe in src/ or bsp/
[ ] No static mut — use StaticCell<Mutex<...>>
[ ] No dyn Trait
[ ] No HAL imports in src/ or bsp/
[ ] No src/control/ importing src/telemetry/ or vice versa
[ ] Storage writes only in publisher / AppContext side
[ ] Watchdog fed in main loop
[ ] Tests written alongside the implementation
[ ] cargo fmt passes
[ ] cargo clippy -D warnings passes
[ ] All three build targets still compile
```
