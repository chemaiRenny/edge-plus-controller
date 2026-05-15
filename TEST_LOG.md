# Edge Plus Controller — Test Results
**Hardware:** `roam-edge-xl` PCB (a4c rev)
**Branch:** `f/hardware-agnostic-design`

Mark a test `PASS` only after observing the expected log output or physical behaviour. Add the log evidence inline. Keep the failure log at the bottom for anything that needed investigation.

---

## 0. Unit Tests

| Test | Status | Evidence |
|------|--------|----------|
| SMS parser (`cargo test`) | **PASS** | All 7 unit tests in `src/telemetry/sms.rs` pass |

---

## 1. Boot, Power, and Watchdog

| Test | Status | Evidence |
|------|--------|----------|
| Boot | **PASS** | `Edge Plus Controller starting core services...` observed |
| Task Spawning | **PASS** | `VCU service: started`, publisher loop, watchdog, GNSS, accel, SMS loops all start within 10 s |
| Watchdog Survival | **PASS** | `rst:0x7 (TG0WDT_SYS_RST)` — MWDT0 fired after ~20 s freeze; both CPUs reset cleanly |
| Panic Recovery | **PASS** | Panic trace printed; device reset and rebooted cleanly |

---

## 2. Telemetry & Modem

| Test | Status | Evidence |
|------|--------|----------|
| Modem Power-On | **PASS** | `power key pressed for 2100ms`, `modem enabled`, `modem successfully initialized` |
| Network Registration | **PASS** | `RegisteredRoaming lac=Some(14090) ci=Some(2678819)` |
| APN & Context Activation | **PASS** | `authenticating with apn Some("iot.safaricom.com")` → `modem successfully activated` |
| NTP Sync | **PASS** | `Publisher: syncing NTP...` → `Publisher: registered on network` |
| OTA Server TCP | **PASS** | Handshake complete, `Publisher: OTA SystemVital sent OK`, `OTA server session complete` |
| Data Server TCP | **PARTIAL** | TCP connect to `data.gpsiot.net:8923` succeeds on some cycles; fails with `Io` error or `TCP connect FAILED` on others. Under investigation (see failure log). |
| Binary Payload Delivery | **PARTIAL** | `Publisher: payload assembled (0 bytes)` — payload consistently empty. Requires CAN bus active (see Section 3). |
| Session Teardown | **PASS** | `disabling modem` logged after every cycle, successful or failed |
| Panic Message Upload | UNTESTED | |
| Publish Failure Backoff | UNTESTED | |

---

## 3. CAN Bus Ingestion

| Test | Status | Evidence |
|------|--------|----------|
| CAN Transceiver Init | UNTESTED | |
| Motor Controller Reception | UNTESTED | |
| BMS Reception | UNTESTED | |
| CAN Transmission | UNTESTED | |
| High-Load Survival | UNTESTED | |
| Payload Non-Empty | UNTESTED | Blocked on CAN bus active |

---

## 4. Vehicle IO & Physical Interfaces

| Test | Status | Evidence |
|------|--------|----------|
| Ignition Input | UNTESTED | |
| Immobilizer Relay — Basic Lock/Unlock | UNTESTED | |
| Immobilizer Safety Gate — In-Motion Block | UNTESTED | |
| Immobilizer Safety Gate — GPS-Only | UNTESTED | |
| Tamper Detection (Box) | UNTESTED | |
| Tamper Detection (Connector) | UNTESTED | |

---

## 5. Non-Volatile Storage & Provisioning

| Test | Status | Evidence |
|------|--------|----------|
| Provisioning Read | **PASS** | `Provisioning: device_id=DeviceId(00000000-00ff-081d-d248-260514ed7168) url=data.gpsiot.net` |
| Lock State Persistence | UNTESTED | |
| Harsh Driving Config Persistence | UNTESTED | |
| Asset Tracker Config Persistence | UNTESTED | |
| Odometer Persistence | UNTESTED | |

---

## 6. Publish Scheduler (HF / LF / LowVoltage)

| Test | Status | Evidence |
|------|--------|----------|
| Boot in HF | **PASS** | Publisher cycles every ~10 s at boot |
| HF → LF on Inactivity | UNTESTED | |
| LF → HF on Motion | UNTESTED | |
| LowVoltage Mode | UNTESTED | |

---

## 7. Inter-Process Communication (IPC)

| Test | Status | Evidence |
|------|--------|----------|
| State Transfer | UNTESTED | |
| Cloud Lock Command End-to-End | UNTESTED | |

---

## 8. SMS Interface

| Test | Status | Evidence |
|------|--------|----------|
| `test` command | UNTESTED | |
| `ggps` — No Fix | UNTESTED | |
| `ggps` — With Fix | UNTESTED | |
| `getio` | UNTESTED | |
| `setdigout 1` — SMS Lock | UNTESTED | |
| `setdigout 0` — SMS Unlock | UNTESTED | |
| `getlockreason` | UNTESTED | |
| `cpureset` | UNTESTED | |
| Wrong password rejected | UNTESTED | (covered by unit test) |
| Unknown command ignored | UNTESTED | (covered by unit test) |

---

## 9. GNSS

| Test | Status | Evidence |
|------|--------|----------|
| Power-On | **PASS** | `lc760z` task starts, NMEA read loop running |
| 3D Fix Acquisition | UNTESTED | |
| Data Integrity Under Load | **FAIL** | `Uart read error: "RxError(FifoOverflowed)"` during active TCP sessions. Pre-existing in roam-edge-xl. Needs larger UART RX buffer or DMA. |
| Odometer Update | UNTESTED | |

---

## 10. Accelerometer

| Test | Status | Evidence |
|------|--------|----------|
| Init | **PASS** | `LIS2DH12: detected OK, configuring...` → `LIS2DH12: ready` |
| No False Positives at Rest | **PASS** | Board stationary — zero motion/harsh events. HP filter rejects gravity DC. |
| Motion Detection | **PASS** | Board moved — `Accel: motion` fires within 100 ms. Confirmed on device. |
| Harsh Driving — Braking | UNTESTED | |
| Harsh Driving — Cornering | UNTESTED | |
| Harsh Driving — Acceleration | UNTESTED | |
| Harsh Events Feed Scheduler | UNTESTED | |
| Harsh Events Feed Immobilizer | UNTESTED | |
| Harsh Events in Payload | UNTESTED | |

---

## 11. Over-The-Air (OTA) Updates

| Test | Status | Evidence |
|------|--------|----------|
| OTA Init | **PASS** | `Current bank: Some(0)`, boot marked successful at startup |
| Chunk Download | UNTESTED | |
| Flash Write | UNTESTED | |
| Interrupted OTA Resume | UNTESTED | |
| Partition Swap & Reboot | UNTESTED | |

---

## Engineering Journal

A chronological record of every significant issue we hit, how we investigated it, and how we fixed it. Written so a new engineer can follow the reasoning, not just the conclusion.

---

### #1 — Modem never connected: `Publisher cycle failed` after exactly 5 s `[RESOLVED]`

**When:** Early bring-up. First time the publisher loop ran end-to-end.

**What we saw:**
```
[INFO ] activating modem
[INFO ] modem enabled
[ERROR] Publisher: cycle failed, retrying in 5 s...
```
The failure came exactly 5 seconds after `modem enabled` every single cycle, with no AT errors in between.

**Investigation:** The 5-second timeout matched the activation timeout in the modem driver. The modem was powering on but the driver was waiting for a `Ready` URC that never arrived — because the modem was coming up cold without a prior reset, so it never emitted the URC.

**Fix:** Added `modem.reset().await` before every activation sequence. This forces a clean cold-boot, after which the modem reliably emits `Ready` and the driver proceeds.

**Lesson:** Never assume a modem left in an unknown state from a previous session. Always reset before activating.

---

### #2 — Network connection refused: `QIACT` fails with `Sim(Generic)` `[RESOLVED]`

**When:** After fixing #1. Modem was now powering on and registering to the network, but context activation failed.

**What we saw:**
```
[INFO ] registered to network
[INFO ] authenticating with apn None
[ERROR] AT command ActivateContext(1) error: Sim(Generic)
[WARN ] QIACT failed, attempt 1/3, retrying after 1s
```
The APN was `None`.

**Investigation:** The `RegistrationConfig` being passed to the modem driver had no APN field populated. The firmware was compiling and running fine — the `None` just silently meant "no APN" and the network rejected the PDP context attachment.

**Fix:** Populated the APN in `RegistrationConfig` with `"iot.safaricom.com"` (Safaricom IoT SIM). After this, `QIACT` succeeded on the first attempt.

**Lesson:** An `Option<&str>` APN field compiles and runs with `None` — the failure only shows up at the network layer. Check AT command parameters when you get a generic modem error.

---

### #3 — Accelerometer completely silent: never fired after `LIS2DH12: ready` `[RESOLVED]`

**When:** During the ESP32-C3 port work. Porting the accelerometer init from `esp-firmware` to `ports/esp32/common`.

**What we saw:**

The board was brought up, LIS2DH12 initialised cleanly, but no matter how hard or fast the board was moved, nothing ever appeared in the logs after `LIS2DH12: ready`. The `accel_loop` task was running (it appeared in task spawning), but completely silent.

We compared against `roam-edge-xl` logs (the reference firmware), which showed:
```
[ERROR] Accelerometer interrupt triggered   ← fires constantly on roam-edge-xl
[ERROR] Accelerometer interrupt triggered
[ERROR] Accelerometer interrupt triggered
```

Our firmware: complete silence.

**Investigation:** Traced the call path:

1. `accel_loop` calls `wait_for_event` in a loop.
2. `wait_for_event` starts with `self.int_pin.wait_for_rising_edge().await`.
3. `wait_for_rising_edge` waits for a LOW→HIGH transition.

The question was: what state is INT1 in when the task starts?

Looking at the init sequence, the LIS2DH12 was configured without a high-pass filter. The interrupt threshold was `0x10` = 16 units = 256 mg in Normal ±2g mode. With the board flat on a table, Z-axis reads ~1 g = 1000 mg. **1000 mg >> 256 mg** — the Z-axis is permanently above threshold, so INT1 was latched HIGH immediately after configuration.

With INT1 already HIGH, `wait_for_rising_edge` was waiting for a LOW→HIGH edge that could never come — the only thing that would pull INT1 LOW was reading the `INT1_SRC` register, which only happens *after* detecting a rising edge. Classic deadlock.

The `esp-firmware` accelerometer (which works) uses `wait_for_high`, not `wait_for_rising_edge`, and explicitly comments: *"can't use wait_for_rising_edge due to the risk of missing the edge."*

The second issue compounded this: even if we had used `wait_for_high`, triggering on gravity would produce constant false positives. The reference firmware enables a high-pass filter on INT1 (`enable_hp_filter(false, false, true)` + `get_ref()`), which strips the DC gravity component so only *changes* in acceleration trigger the interrupt. Our port was missing this entirely.

**Fix (commit `c2f9088`):**

In `ports/esp32/common/src/accel.rs`:
- Changed `wait_for_rising_edge` → `wait_for_high` with a 10 ms debounce (time since last event).
- Added INT1 reconfiguration after every interrupt clear (LIS2DH12 datasheet recommends this).

In `ports/esp32/esp32s3/src/lib.rs` init:
- Added `enable_hp_filter(false, false, true)` — strips DC gravity from INT1.
- Added `get_ref()` — clears the HP reference register (required after enabling HP filter).
- Added `set_bdu(true)` — block data update, prevents reading mixed high/low bytes from two samples.
- Added `set_fs(FullScale::G2)` — explicit full-scale, was relying on power-on default.
- Added `int1().get_src()` at the end of init — drains any interrupt that fired during configuration so INT1 is LOW before the task's first `wait_for_high`.

**Confirmed working:** Board moved → `Accel: motion` logs appear immediately. Board stationary → no false positives.

**Lesson:** When porting sensor drivers, always check the reference implementation's interrupt strategy. `wait_for_rising_edge` and `wait_for_high` are not interchangeable with latched interrupts. And always check for DC bias sources (gravity!) before setting an interrupt threshold.

---

### #4 — Data server TCP handshake intermittently fails `[OPEN]`

**When:** Observed during cloud integration testing.

**What we saw:**
```
[INFO ] Publisher: dialing TCP to data.gpsiot.net:8923
[INFO ] Publisher: TCP socket opened OK
[ERROR] Publisher: Elevate handshake FAILED: Io
```
Or on some cycles:
```
[ERROR] Publisher: TCP connect to data.gpsiot.net:8923 FAILED
```
The OTA server (port 8888) connects reliably on the same modem session. Port 8923 is the data server.

**What we know so far:** The failure is not consistent — some cycles succeed, some fail. The OTA session completes first (connects to port 8888, exchanges the `SystemVital`), and then the data session is attempted. The failure may be a socket state issue left over from the OTA session, or a server-side intermittency.

**Status:** Under investigation. Next step: check whether skipping the OTA session changes the data server success rate.

---

### #5 — GNSS UART FIFO overflow under modem load `[OPEN / PRE-EXISTING]`

**When:** Noticed during any active TCP session.

**What we saw:**
```
[ERROR] Uart read error: "RxError(FifoOverflowed)"
[ERROR] Uart read error: "RxError(FifoOverflowed)"
```
Two consecutive overflows, both during an active TCP handshake.

**What we know:** This is not a new bug — the same error appears in `roam-edge-xl` (the reference firmware) under identical conditions. The LC760Z GNSS module outputs NMEA sentences at a fixed baud rate. When the modem task is CPU-bound (TCP connect, data send), the Embassy executor doesn't schedule the GNSS `io_task` fast enough to drain the hardware UART FIFO (128 bytes on ESP32). Data is lost.

**Impact:** GNSS sentences are dropped silently. If this happens mid-fix, the parsed position may be stale. In practice this is a brief burst during each modem session and the GNSS recovers on the next sentence.

**Status:** Pre-existing. The fix is to increase the UART RX software buffer size in the `Uart` init, or switch to DMA-driven UART reception so the hardware buffers more data without CPU involvement. Not blocking current milestone.

---

### #6 — Binary payload always 0 bytes `[OPEN / EXPECTED]`

**When:** Every bench test session.

**What we saw:**
```
[INFO ] Publisher: payload assembled (0 bytes)
```

**What we know:** `collect_shared_state_bytes` packs only `Some(_)` fields from `SharedVehicleState`. All fields are `None` because the CAN bus is not connected on the bench — no motor controller, no BMS. The VCU service is running and waiting for frames that never arrive.

**Status:** Expected on the bench. Will resolve once tested with the full vehicle harness connected. Not a firmware bug.
