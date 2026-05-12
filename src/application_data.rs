//! # Application Data
//!
//! Defines two key types:
//!
//! 1. [`ApplicationData`] — the persistent state layout stored in flash.
//!    Serialised with `postcard` and protected by a CRC checksum inside
//!    `bootloader_interface::Storage`.
//!
//! 2. [`SharedVehicleState`] — the in-memory, real-time snapshot of vehicle
//!    telemetry, written by the VCU service and read by the Publisher.
//!
//! ## Separation of Concerns
//!
//! These two types are deliberately kept in the same module because they share
//! characteristic types from `elevate_characteristics_roam`. However they
//! serve entirely different roles:
//!
//! | Type                  | Persistent? | Shared via   | Updated by      |
//! |-----------------------|-------------|--------------|-----------------|
//! | `ApplicationData`     | Yes (flash) | `Storage<N>` | Publisher / VCU |
//! | `SharedVehicleState`  | No (RAM)    | `Watch`      | VCU service     |

use elevate_characteristics::core::AssetTrackerConfig;
use elevate_characteristics_roam::{
    BatteryCellVolts, BatteryCharge, BatteryDetails, BatteryHealth, BatteryMeta, BatteryNtc,
    BatterySerial, BatterySocTemp, ControllerStatus, ControllerToDisplay, Ignition, LockStatus,
    ScreenStats, Tamper,
};
use heapless::String;
use msgpck_rs::{MsgPack, MsgUnpack};

// ─── Harsh Driving Configuration ──────────────────────────────────────────────

/// Thresholds for harsh driving event detection, persisted to flash.
///
/// Loaded by the accelerometer task at startup. Can be updated remotely via
/// the cloud publisher and written back to flash so thresholds survive reboots.
///
/// Values are stored as **millig** (1/1000 g) to avoid f32 (which does not
/// implement `Hash`). Convert to f32 for the detection algorithm:
/// `threshold_g = field as f32 / 1000.0`
///
/// Default values match the factory calibration from `elevate-firmware-esp`.
#[derive(MsgPack, MsgUnpack, Hash, defmt::Format, Clone)]
pub struct HarshDrivingConfig {
    /// Harsh acceleration threshold in millig (default 300 = 0.30 g).
    pub acceleration_threshold_mg: u16,
    /// Harsh braking threshold in millig (default 400 = 0.40 g).
    pub brake_threshold_mg: u16,
    /// Harsh cornering threshold in millig (default 350 = 0.35 g).
    pub corner_threshold_mg: u16,
}

impl HarshDrivingConfig {
    pub const fn new() -> Self {
        Self {
            acceleration_threshold_mg: 300,
            brake_threshold_mg: 400,
            corner_threshold_mg: 350,
        }
    }
}

impl Default for HarshDrivingConfig {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Persistent Storage ───────────────────────────────────────────────────────

/// The application's persistent state, serialised to flash via msgpack.
///
/// Stored in a dedicated flash region via the platform's [`bsp::storage::AppStorage`]
/// implementation and survives reboots and firmware updates. Only add fields
/// that are genuinely required to persist across power cycles.
///
/// # Flash budget
///
/// The ESP32-S3 backend allocates `APPLICATION_DATA_LENGTH` (4 KiB) for this
/// struct. Add fields conservatively — flash writes are expensive and the
/// msgpack-encoded size must remain under that limit.
#[derive(MsgPack, MsgUnpack, Default, defmt::Format, Clone)]
pub struct ApplicationData {
    /// Whether the vehicle is currently immobilized.
    pub lock_status: bool,
    /// Asset tracker timing configuration (set remotely via cloud).
    pub asset_tracker_config: RoamConfig,
    /// Harsh driving detection thresholds (set remotely via cloud).
    pub harsh_driving: HarshDrivingConfig,
    /// Last crash/panic message, written by the panic handler before reset.
    ///
    /// Uploaded to the cloud on next successful connection so faults can be
    /// diagnosed remotely. Cleared after successful upload.
    pub panic_message: String<1024>,
    /// Cumulative odometer reading stored as (total km × 10) to preserve one
    /// decimal place without floating point. Updated by the GNSS odometer task.
    pub odometer_km_10: u32,
    /// OTA download state, persisted so an interrupted OTA can resume after reboot.
    ///
    /// Only present on the ESP32-S3 build where `esp_hal_ota` is available.
    #[cfg(feature = "port-esp32s3")]
    pub ota_state: elevate_firmware_esp::ota::OtaState,
}

#[cfg(feature = "port-esp32s3")]
impl elevate_firmware_esp::ota::OtaStorage for ApplicationData {
    fn set_ota_state(&mut self, state: elevate_firmware_esp::ota::OtaState) {
        self.ota_state = state;
    }
    fn get_ota_state(&self) -> elevate_firmware_esp::ota::OtaState {
        self.ota_state.clone()
    }
}

// ─── Asset Tracker Config ─────────────────────────────────────────────────────

/// Roam-specific asset tracker configuration, wrapping the upstream type.
///
/// Provides a `const fn new()` with sensible production defaults.
#[derive(MsgPack, MsgUnpack, Hash, defmt::Format, Clone)]
pub struct RoamConfig(pub AssetTrackerConfig);

impl RoamConfig {
    /// Production defaults:
    ///
    /// | Parameter                          | Value       |
    /// |------------------------------------|-------------|
    /// | `high_frequency_trigger_timeout`   | 2 min       |
    /// | `high_frequency_vitals_update_rate`| 10 s        |
    /// | `low_frequency_location_timeout`   | 10 min      |
    /// | `low_frequency_report_interval`    | 8 h         |
    pub const fn new() -> Self {
        Self(AssetTrackerConfig {
            high_frequency_trigger_timeout: 2 * 60,
            high_frequency_vitals_update_rate: 10,
            low_frequency_location_timeout: 10 * 60,
            low_frequency_report_interval: 60 * 60 * 8,
        })
    }
}

impl Default for RoamConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl core::ops::Deref for RoamConfig {
    type Target = AssetTrackerConfig;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl core::ops::DerefMut for RoamConfig {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

// ─── Shared Vehicle State ─────────────────────────────────────────────────────

/// In-memory snapshot of the latest vehicle telemetry.
///
/// This is the central data structure that replaces the old IMC protocol.
/// The VCU service owns a `Watch<CriticalSectionRawMutex, SharedVehicleState, 2>`
/// sender and writes to it after each CAN frame or IO poll. The Publisher reads
/// the latest value from the matching receiver when it is time to upload.
///
/// ## Key Invariants
///
/// - Fields are `Option<T>` to distinguish "not yet received" from "received as
///   zero/false". Only publish fields that have `Some(_)` values.
/// - `battery_serial_buf` is a scratch buffer used to reassemble the 3-part
///   battery serial number across CAN frames.
/// - All characteristic types must implement `Clone` (required by `Watch`).
#[derive(Default, Clone)]
pub struct SharedVehicleState {
    // ── Motor / Display ────────────────────────────────────────────────────
    pub screen_stats: Option<ScreenStats>,
    pub ctrl_disp: Option<ControllerToDisplay>,
    pub controller_status: Option<ControllerStatus>,

    // ── Battery Pack ───────────────────────────────────────────────────────
    pub battery_charge: Option<BatteryCharge>,
    pub battery_health: Option<BatteryHealth>,
    pub battery_details: Option<BatteryDetails>,
    pub battery_meta: Option<BatteryMeta>,
    pub battery_ntc: Option<BatteryNtc>,
    pub battery_cell_volts: Option<BatteryCellVolts>,
    pub battery_soc_temp: Option<BatterySocTemp>,
    pub battery_serial: Option<BatterySerial>,
    /// Scratch buffer for multi-frame battery serial number reassembly.
    /// Populated across three CAN messages (SpBattery20/21/22) before
    /// `battery_serial` is set.
    pub battery_serial_buf: [u8; 21],

    // ── Vehicle IO ─────────────────────────────────────────────────────────
    pub ignition: Option<Ignition>,
    pub lock_status: Option<LockStatus>,
    pub tamper: Option<Tamper>,
}
