# Edge Plus Controller — Hardware Validation Spec
**Hardware:** `roam-edge-xl` PCB (a4c rev)
**Firmware Target:** ESP32-S3 (`port-esp32s3`)

Living test specification. Every row maps directly to `test_results.md`. Update `test_results.md` after each test run; update this file whenever a subsystem or failure mode is added.

> [!IMPORTANT]
> This firmware runs modem, CAN, GNSS, accelerometer, SMS, and storage concurrently in a single cooperative async executor. Tests must verify that subsystems work **under load from one another**, not just in isolation.

---

## 0. Unit Tests (cargo)

Run before every hardware session to catch regressions early.

- **SMS parser:** `cargo test -p edge-plus-controller` — verifies all `SmsCommand::from_sms` cases (test, ggps, getio, setdigout 0/1, cpureset, getlockreason, wrong password, unknown command). These tests are in `src/telemetry/sms.rs`.

---

## 1. Boot, Power, and Watchdog

- **Boot:** Flash the binary. Verify serial output shows the banner and `Edge Plus Controller starting core services...` without crashing.
- **Task Spawning:** Verify logs show `VCU service: started`, both `can_poll_loop` and the publisher loop, plus peripheral tasks (watchdog, GNSS, accel, SMS) all appearing within the first 10 s.
- **Watchdog Survival:** Let the device idle for 5 minutes with no active cloud session. Verify no reboot. Confirms the TWDT is fed even when the modem cycle is sleeping.
- **Panic Recovery:** Force a panic. Verify the device resets and boots cleanly on the next cycle. Then verify the `panic_message` field is non-empty when the next cloud connection succeeds (see Section 2 — Panic Upload).

---

## 2. Telemetry & Modem

- **Modem Power-On:** Verify the modem powers on, responds to AT commands, and the SIM is detected (`CPIN` succeeds).
- **Network Registration:** Verify registration logs show `RegisteredHome` or `RegisteredRoaming` with a valid LAC and CI.
- **APN & Context Activation:** Verify the APN is set and `QIACT` succeeds (no `Sim(Generic)` errors).
- **NTP Sync:** Verify `Publisher: syncing NTP...` is followed by a valid timestamp and the publisher proceeds.
- **OTA Server TCP:** Verify `Publisher: dialing OTA server` connects successfully, the ElevateClient handshake completes, and `OTA SystemVital sent OK` is logged.
- **Data Server TCP:** Verify `Publisher: dialing TCP to data.gpsiot.net:8923` connects and `payload assembled` shows > 0 bytes (requires CAN bus active — see Section 3), and the Elevate handshake succeeds.
- **Binary Payload Delivery:** Verify the cloud backend receives and decodes the MsgPack payload (check last-seen timestamp and characteristic values on the device in the Elevate dashboard).
- **Session Teardown:** Verify the modem is disabled after every publish cycle, successful or failed. No cycle should leave the modem active.
- **Panic Message Upload:** After triggering a panic and rebooting, verify the next successful cloud session uploads the panic message and clears `ApplicationData.panic_message` from flash afterwards.
- **Publish Failure Backoff:** Force repeated TCP failures (e.g., disable antenna). Verify the retry delay doubles each cycle (5 s → 10 s → 20 s … capped at 300 s). The cap matters — an uncapped backoff would delay recovery indefinitely.

---

## 3. CAN Bus Ingestion

> [!WARNING]
> The ESP32-S3 has a single TWAI peripheral. Verify the `roam-edge-xl` PCB wiring — Motor Controller and BMS may share the same physical bus or be bridged.

- **CAN Transceiver Init:** Verify the TWAI driver initializes without error at boot.
- **Motor Controller Reception:** Power the motor controller. Verify VCU service ingests 500 kbit/s frames and populates `SharedVehicleState` fields (`controller_status`, `screen_stats`, `ctrl_disp`).
- **BMS Reception:** Power the BMS. Verify all battery fields (`battery_charge`, `battery_health`, `battery_details`, `battery_meta`, `battery_ntc`, `battery_cell_volts`, `battery_soc_temp`) are populated, and the 3-part battery serial is correctly reassembled from `SpBattery20/21/22` frames.
- **CAN Transmission:** Trigger a CAN reply (e.g., SOC relay inject). Verify the frame appears on the bus.
- **High-Load Survival:** Flood the CAN bus. Verify `vcu_loop` does not drop critical frames and the publisher still completes its cycle.
- **Payload Non-Empty:** With CAN active, verify `Publisher: payload assembled (N bytes)` where N > 0. This is the most reliable end-to-end check that the CAN→SharedVehicleState→publisher pipeline is fully wired.

---

## 4. Vehicle IO & Physical Interfaces

- **Ignition Input:** Toggle the physical ignition line. Verify `state.ignition` updates immediately and triggers an out-of-band publish.
- **Immobilizer Relay — Basic Lock/Unlock:** Send a lock command from the cloud when the vehicle is stationary. Verify the GPIO toggles, the relay actuates, and the lock state persists across reboot (see Section 5).
- **Immobilizer Safety Gate — In-Motion Block:** Send a lock command while the vehicle is moving (GPS speed > 5 km/h or accelerometer recently triggered). Verify the command is **deferred** (log: `Immobilizer: not safe to lock, deferring...`) and not applied until the vehicle has been stationary for 5 s.
- **Immobilizer Safety Gate — GPS-Only:** With no GNSS fix, verify the device falls back to the accelerometer guard alone (log: `Immobilizer: no GNSS fix available, relying on accelerometer guard`).
- **Tamper Detection (Box):** Trigger the enclosure tamper switch. Verify `state.tamper.enclosure` registers `TamperDetected`.
- **Tamper Detection (Connector):** Disconnect the main harness. Verify `state.tamper.connector` registers `TamperDetected`.

---

## 5. Non-Volatile Storage & Provisioning

- **Provisioning Read:** Verify `Provisioning: device_id=... url=...` is logged at boot. Zeros in the device ID means the NVS partition was not flashed.
- **Lock State Persistence:** Lock the vehicle. Reboot. Verify the device comes up in the `Locked` state (reads `ApplicationData.lock_status` from flash correctly).
- **Harsh Driving Config Persistence:** Update the thresholds via a cloud device request. Reboot. Verify the custom thresholds are loaded from flash and the default values are NOT used.
- **Asset Tracker Config Persistence:** Update the HF/LF intervals via cloud. Reboot. Verify the scheduler uses the saved intervals (`high_frequency_vitals_update_rate`, `low_frequency_report_interval`).
- **Odometer Persistence:** Accumulate GNSS odometer distance. Reboot. Verify the counter (`odometer_km_10`) resumes from the saved value.

---

## 6. Publish Scheduler (HF / LF / LowVoltage)

The scheduler drives how often the publisher wakes up. Incorrect transitions waste battery or drop data.

- **Boot in HF:** Verify the device starts in HF mode and publishes every 10 s (default `high_frequency_vitals_update_rate`).
- **HF → LF on Inactivity:** Leave the device stationary. After `high_frequency_trigger_timeout` (default 2 min) with no accelerometer interrupt, verify the scheduler logs `→ LF` and the publish interval increases to `low_frequency_report_interval` (default 8 h).
- **LF → HF on Motion:** While in LF mode, move the board. Verify the scheduler detects motion and logs `→ HF` within one polling tick (≤ 10 s).
- **LowVoltage Mode:** Trigger `enter_low_voltage()` (requires battery monitor integration or direct call). Verify the publish interval matches LF and the log shows `→ LowVoltage`.

---

## 7. Inter-Process Communication (IPC)

- **State Transfer:** Inject a mock CAN frame to change battery SOC. Trigger a publish cycle. Verify the cloud receives the updated SOC — confirms the `PubSubChannel` propagated `SharedVehicleState` instantly.
- **Cloud Lock Command End-to-End:** Send a `SetLock` from the Elevate Cloud. Verify: (1) publisher receives and deserializes it, (2) `PENDING_LOCK_REQUEST` is set, (3) immobilizer task actuates the relay, (4) reason `LockReason::Cloud` is stored.

---

## 8. SMS Interface

The SMS interface is a critical out-of-band control path — it must work when the cloud is unreachable. All commands require the password prefix `test 7182`.

- **`test` Command:** Send `test 7182 test`. Verify reply `test received`.
- **`ggps` — No Fix:** Send with no GNSS fix active. Verify reply `No GPS fix`.
- **`ggps` — With Fix:** Send with a valid GNSS fix. Verify reply contains `Lat:... Lon:... http://maps.google.com/...`.
- **`getio`:** Verify reply reflects current immobilizer state (`DO1:0` or `DO1:1`).
- **`setdigout 1` — SMS Lock:** Send the lock command via SMS. Verify the relay actuates, and `LAST_LOCK_REASON` is set to `LockReason::Sms`.
- **`setdigout 0` — SMS Unlock:** Verify the relay releases.
- **`getlockreason`:** After a cloud lock, verify reply `LR:cloud`. After an SMS lock, verify `LR:sms`. After a SIM-missing boot lock, verify `LR:no_sim`.
- **`cpureset`:** Verify the device reboots cleanly.
- **Wrong Password:** Send `wrong 1234 test`. Verify no reply is sent and the command is silently ignored.
- **Unknown Command:** Send `test 7182 doesnotexist`. Verify `SMS: unrecognised command` is logged and no reply is sent.

---

## 9. GNSS

- **Power-On:** Verify the `lc760z` task starts without error and begins reading NMEA data.
- **3D Fix Acquisition:** With a clear sky view, verify the publisher's GNSS field transitions from no-fix to a valid lat/lon/altitude.
- **Data Integrity Under Load:** During an active modem session (TCP connect + payload send), verify the GNSS `io_task` does not log repeated `FifoOverflowed` errors. If overflows occur, the UART RX buffer needs increasing.
- **Odometer Update:** Drive a known distance. Verify `odometer_km_10` increments and matches the expected distance within tolerance.

---

## 10. Accelerometer

- **Init:** Verify `LIS2DH12: detected OK, configuring...` and `LIS2DH12: ready` appear at boot with no config step errors.
- **No False Positives at Rest:** Place the board stationary for 30 s after init. Verify zero `Accel: motion` or `Accel: harsh event` logs. Tests that the HP filter rejects the 1 g gravity DC component on Z.
- **Motion Detection:** Sharply move the board. Verify `Accel: motion` appears within 100 ms. Tests `wait_for_high` and the INT1 latch end-to-end.
- **Harsh Driving — Braking:** Simulate sharp deceleration > ~400 mg longitudinal. Verify `Accel: harsh event` with `Braking` kind.
- **Harsh Driving — Cornering:** Simulate lateral movement > ~350 mg. Verify `Cornering` harsh event.
- **Harsh Driving — Acceleration:** Simulate rapid acceleration > ~300 mg. Verify `Acceleration` harsh event.
- **Harsh Events Feed Scheduler:** Verify that a motion event sets `LAST_ACCELEROMETER_INTERRUPT` and causes the scheduler to stay in / transition to HF mode.
- **Harsh Events Feed Immobilizer:** Move the board, then immediately issue a lock command. Verify the immobilizer defers (log: `recent accelerometer interrupt ... deferring`).
- **Harsh Events in Payload:** After triggering a harsh event, verify the next publish cycle includes it in the MsgPack payload delivered to the cloud.

---

## 11. Over-The-Air (OTA) Updates

- **OTA Init:** Verify `Current bank: Some(0)` (or `Some(1)`) at boot and `mark_boot_successful` completes without error.
- **Chunk Download:** Trigger an OTA update from the cloud. Verify binary chunks are downloaded over the active socket without CAN frame drops in the `vcu_loop` (watch for gaps in CAN timestamps during the download).
- **Flash Write:** Verify `OtaHandler` writes chunks to the inactive bank without errors.
- **Interrupted OTA Resume:** Start an OTA download, then reboot mid-way. Verify `ApplicationData.ota_state` was persisted and the download resumes from the correct offset on the next cloud session.
- **Partition Swap & Reboot:** After a complete download, verify the bootloader swaps the active partition, the new firmware boots, and `mark_boot_successful` runs on the new image.
