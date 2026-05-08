# Flawless Feature Parity Review: Unified Implementation Plan

This document serves as an exhaustive, line-by-line architectural review comparing the functionality present in the legacy `mcu-firmware` and `vcu-firmware` codebases (as adapted for the `roam-edge-xl` hardware) against the proposed `implementation_plan.md`. 

The goal is to ensure **zero features are missed** and that the hexagonal architecture remains perfectly intact. I have identified exactly **9 features and architectural gaps** that are missing from the current plan.

---

## 🚨 Section 1: Critical Missing Hardware Traits (BSP Abstractions)

The core principle of `edge-plus-controller` is that `src/` must remain hardware-agnostic. However, the current plan fails to define BSP traits for several essential legacy capabilities.

### 1. GNSS Architecture Mismatch
- **Missing from Plan:** The plan (Phase 8) assumes GNSS data is read from the `eg915u` modem via AT commands. 
- **Legacy Implementation:** Both the legacy tracker and the `roam-edge-xl` board utilize a dedicated external Quectel `Lc760z` GNSS chip operating on a dedicated UART (`UART1`). 
- **Required Action:** The BSP (`bsp/src/`) must define a `GnssReceiver` trait. The ESP32 port must implement this by binding `UART1` to the `Lc760z` driver.

### 2. ADC & Battery Voltage Monitoring
- **Missing from Plan:** The plan (Phase 10) dictates transitioning to `LowVoltage` mode but provides no mechanism to read voltage.
- **Legacy Implementation:** The firmware actively samples both internal (backup) and external (vehicle) batteries using voltage dividers on `ADC1`. 
- **Required Action:** Add a `bsp::adc::BatteryMonitor` trait exposing `internal_voltage()` and `external_voltage()`.

### 3. LED Diagnostics
- **Missing from Plan:** Zero mention of LEDs.
- **Legacy Implementation:** The device drives 3 critical state LEDs (`power_led`, `conn_led`, `gnss_led`) to communicate faults, network searches, and GPS fixes to installers.
- **Required Action:** Add a `bsp::led::StatusIndicators` trait. The core logic must command these LEDs natively via the operating state machine.

### 4. MCU Core Temperature (TSENS)
- **Missing from Plan:** No mention of core temperature telemetry.
- **Legacy Implementation:** Both `mcu-firmware` (via nRF Temp) and `roam-edge-xl` (via ESP32 `TempSensor`) read the microcontroller's internal temperature to publish in system vitals.
- **Required Action:** Add a `bsp::sensor::Temperature` trait.

### 5. System Lifecycle & Reboots
- **Missing from Plan:** Phase 7 mentions "Reboot into new firmware" after an OTA update without providing an abstraction to do so.
- **Legacy Implementation:** Direct access to `scb::sys_reset()` or `esp_hal::reset`.
- **Required Action:** Add a `bsp::system::Lifecycle` trait exposing a hardware-agnostic `reset()` function.

---

## 🚨 Section 2: Missing Core Business Logic & Software Features

### 6. Panic Handler Flash Storage
- **Missing from Plan:** Panic handler (Phase 5) only maps `esp_backtrace` to UART.
- **Legacy Implementation:** `mcu-firmware/src/panic_handler.rs` formats `core::panic::PanicInfo` into a 1024-byte string, saves it to Flash (`ApplicationData.panic_message`), and reboots. The telemetry publisher pushes this string to the cloud on the next boot so crashes are tracked globally.
- **Required Action:** Ensure `PanicMessageStorage` is included in the flash layout and implement a custom panic handler in `src/main.rs` that writes to flash before delegating to `esp_backtrace`.

### 7. Harsh Driving Configuration
- **Missing from Plan:** Phase 5 only mentions `AssetTrackerConfig`.
- **Legacy Implementation:** The accelerometer logic uses `HarshDrivingConfig` (acceleration, braking, cornering, and accident thresholds). 
- **Required Action:** Ensure `HarshDrivingConfig` is fully serialized and deserialized in the `AppStorage` trait implementation.

### 8. VCU IO Latching (Critical Timing Bug)
- **Missing from Plan:** Phase 3 models IO as simple polling inputs (`context.io.tamper_box().await.unwrap_or(false)`). 
- **Legacy Implementation:** `vcu-firmware/vcu/src/vcu_io.rs` uses `AtomicBool` interrupt latches. If a tamper signal spikes high for 1ms between CAN frames, the `alert` flag latches until explicitly cleared.
- **Required Action:** If `vcu_service.rs` sequentially polls IO inside a loop blocked by CAN ingestion, it **will miss** momentary tamper pulses. The `Esp32S3VcuIo` implementation MUST use GPIO edge interrupts (`wait_for_change()`) or internal hardware latching to ensure transient events are passed to the core logic.

### 9. OTA Cryptographic Keys (PSK)
- **Missing from Plan:** Phase 5 says "replace ProvisionInfo::from_uicr() with ESP32 NVS". 
- **Legacy Implementation:** The `ElevateClient` requires a Pre-Shared Key (PSK) to generate nonces for secure OTA server connections.
- **Required Action:** Ensure the provisioning logic extracts (or hardcodes, as seen in `roam-edge-xl` line 223) the `psk_bytes` before establishing OTA TCP sockets.

---

## 🛠️ Actionable Next Steps

To prevent any capability regression and ensure absolute parity, I propose modifying the existing `implementation_plan.md` to inject a **Phase 1.5 - BSP & Configuration Expansion**. 

This phase will focus strictly on setting up the 9 missing interfaces above. Once complete, we can seamlessly resume Phase 2 (CAN) knowing the foundation is structurally flawless. 

Are you satisfied with this comprehensive review, and do you authorize me to inject these 9 corrections directly into `implementation_plan.md`?
