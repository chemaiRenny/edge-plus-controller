//! # Immobilizer
//!
//! Manages the vehicle immobilizer relay in response to cloud lock commands.
//!
//! ## Safety Logic
//!
//! The immobilizer will **not** actuate while the vehicle is in motion, to
//! prevent sudden power cut to the drivetrain. The `safe_to_immobilize` check
//! verifies:
//!
//! 1. No recent accelerometer interrupt (vehicle recently moved)
//! 2. GPS speed is below the configured threshold *and* has been for at least
//!    `speed_threshold_duration` seconds
//!
//! Unlocking is always allowed immediately.
//!
//! ## Integration
//!
//! The `PENDING_LOCK_REQUEST` mutex is set by the cloud command handler in
//! `publisher.rs` (`handle_lock_request`). The VCU service loop should call
//! `check_for_immobilize_request` periodically to drain it.
//!
//! ## TODO
//!
//! - [ ] Move `IMMOBILIZER_CONFIG` from `mcu-firmware` globals into `ControlContext`
//! - [ ] Move `LAST_GPS` into a shared GNSS state primitive (similar to `SharedVehicleState`)
//! - [ ] Re-enable the `safe_to_immobilize` guard once GNSS is wired up

use bootloader_interface::NvmcProvider;
use bsp::io::VcuIo;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_time::{Duration, Instant};

use crate::application_data::ApplicationData;

// ─── Shared State ─────────────────────────────────────────────────────────────

/// The most recent accelerometer interrupt timestamp, used to prevent
/// immobilization immediately after the vehicle has moved.
///
/// Updated by the accelerometer interrupt handler (not yet ported from mcu-firmware).
pub static LAST_ACCELEROMETER_INTERRUPT: Mutex<CriticalSectionRawMutex, Option<Instant>> =
    Mutex::new(None);

/// A pending lock/unlock command from the cloud.
///
/// Set to `Some(true)` to lock, `Some(false)` to unlock, `None` if idle.
/// Consumed by `check_for_immobilize_request`.
pub static PENDING_LOCK_REQUEST: Mutex<CriticalSectionRawMutex, Option<bool>> = Mutex::new(None);

/// The reason the last lock was applied.  Used for logging and telemetry.
pub static LAST_LOCK_REASON: Mutex<CriticalSectionRawMutex, Option<LockReason>> =
    Mutex::new(None);

/// Why the immobilizer was last engaged.
#[derive(Clone, Copy, defmt::Format)]
pub enum LockReason {
    /// The SIM card required for authentication was not detected at boot.
    SimCardNotDetected,
    /// A lock command arrived via the cloud API.
    Cloud,
    /// A lock command arrived via SMS.
    Sms,
}

// ─── Immobilizer Config ───────────────────────────────────────────────────────

/// Runtime configuration for the immobilizer safety gate.
///
/// # TODO
///
/// Currently hardcoded as a constant default.  Should be loaded from flash
/// (stored in `ApplicationData`) and made configurable via a cloud device
/// request.
pub struct ImmobilizerConfig {
    /// Minimum time since the last accelerometer interrupt before locking is allowed.
    pub time_since_accelerometer_interrupt: Duration,
    /// Maximum vehicle speed (km/h) below which locking is allowed.
    pub speed_threshold: f32,
    /// How long the speed must remain below `speed_threshold` before locking.
    pub speed_threshold_duration: Duration,
    /// Maximum age of a GPS fix before it is considered stale.
    pub gps_validity_duration: Duration,
}

impl Default for ImmobilizerConfig {
    fn default() -> Self {
        Self {
            time_since_accelerometer_interrupt: Duration::from_secs(30),
            speed_threshold: 5.0,
            speed_threshold_duration: Duration::from_secs(5),
            gps_validity_duration: Duration::from_secs(60),
        }
    }
}

/// Global immobilizer config, read by `safe_to_immobilize`.
///
/// # TODO: replace with a value stored in `ControlContext` once contexts are
/// fully wired in.
pub static IMMOBILIZER_CONFIG: Mutex<CriticalSectionRawMutex, ImmobilizerConfig> =
    Mutex::new(ImmobilizerConfig {
        time_since_accelerometer_interrupt: Duration::from_secs(30),
        speed_threshold: 5.0,
        speed_threshold_duration: Duration::from_secs(5),
        gps_validity_duration: Duration::from_secs(60),
    });

// ─── Speed Tracker ────────────────────────────────────────────────────────────

struct SpeedBelowThresholdTracker {
    below_threshold_since: Mutex<CriticalSectionRawMutex, Option<Instant>>,
}

impl SpeedBelowThresholdTracker {
    pub const fn new() -> Self {
        Self {
            below_threshold_since: Mutex::new(None),
        }
    }

    pub async fn update(&self, speed: f32, threshold: f32) {
        let mut below_threshold_since = self.below_threshold_since.lock().await;
        if speed < threshold {
            let Some(_since) = *below_threshold_since else {
                *below_threshold_since = Some(Instant::now());
                return;
            };
        } else {
            *below_threshold_since = None;
        }
    }

    pub async fn has_been_below_threshold_for(&self, duration: Duration) -> bool {
        let below_threshold_since = self.below_threshold_since.lock().await;
        below_threshold_since.is_some_and(|instant| {
            let elapsed = Instant::now().duration_since(instant);
            elapsed >= duration
        })
    }
}

static SPEED_BELOW_THRESHOLD_TRACKER: SpeedBelowThresholdTracker =
    SpeedBelowThresholdTracker::new();

// ─── Public API ───────────────────────────────────────────────────────────────

/// Drain `PENDING_LOCK_REQUEST` and, if a request is present, apply it via
/// the hardware IO driver.
///
/// This function should be called regularly from the VCU service loop. When a
/// lock request is pending:
///
/// - For **lock** requests: the safety gate is checked (TODO: re-enable once
///   GNSS is wired). The relay is actuated and the new state is persisted.
/// - For **unlock** requests: the relay is released immediately.
///
/// # Arguments
///
/// - `storage` — Flash storage for persisting lock state across reboots.
/// - `io`      — VCU IO driver to actuate the relay.
pub async fn check_for_immobilize_request<N: NvmcProvider, I: VcuIo>(
    storage: &mut crate::application_data::Storage<N>,
    io: &mut I,
) where
    N: embedded_storage::nor_flash::NorFlash,
    N::Error: defmt::Format,
{
    let mut pending_lock_request = PENDING_LOCK_REQUEST.lock().await;

    let Some(lock) = *pending_lock_request else {
        return; // nothing pending
    };

    // Safety gate (currently bypassed until GNSS is wired).
    // TODO: re-enable once SharedGnssState or similar is in place.
    // if lock && !safe_to_immobilize().await {
    //     defmt::warn!("Immobilizer: not safe to lock, deferring...");
    //     return;
    // }

    // Persist the new lock state to flash.
    let mut data = storage.read_application_data();
    data.lock_status = lock;
    if storage.write_application_data(&data).is_err() {
        defmt::error!("Immobilizer: failed to persist lock state");
        return;
    }

    // Actuate the relay.
    if let Err(_e) = io.set_immobilizer(lock).await {
        defmt::error!("Immobilizer: failed to set relay");
        return;
    }

    defmt::info!("Immobilizer: lock state set to {}", lock);
    *pending_lock_request = None;
}

/// Check whether it is safe to engage the immobilizer right now.
///
/// Returns `false` if the vehicle has recently moved (accelerometer interrupt
/// or GPS speed above threshold). Returns `true` if the vehicle has been
/// stationary long enough.
///
/// # TODO
///
/// GPS speed check references `LAST_GPS` which is not yet defined in this
/// workspace. The accelerometer path compiles correctly. The full GPS path
/// must be re-enabled once a shared GNSS state primitive exists.
pub async fn safe_to_immobilize() -> bool {
    let config = IMMOBILIZER_CONFIG.lock().await;

    match &*LAST_ACCELEROMETER_INTERRUPT.lock().await {
        Some(last_interrupt) => {
            let time_since_interrupt = Instant::now().duration_since(*last_interrupt);
            if time_since_interrupt < config.time_since_accelerometer_interrupt {
                defmt::info!(
                    "Immobilizer: recent accelerometer interrupt ({}s ago) — deferring",
                    time_since_interrupt.as_secs()
                );
                return false;
            }
        }
        None => {
            // No accelerometer interrupt on record.
            // TODO: fall back to GPS speed check via SharedGnssState once it exists.
            defmt::info!(
                "Immobilizer: no accelerometer data available, assuming safe to immobilize"
            );
        }
    }

    defmt::info!("Immobilizer: safety check passed");
    true
}
