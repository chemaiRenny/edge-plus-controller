//! # Publish Scheduler
//!
//! FSM that determines when to call [`Publisher::publish`] and with which
//! [`OperatingMode`].
//!
//! ## State Transitions
//!
//! ```text
//!  ┌─────────┐  motion detected  ┌─────────┐
//!  │   LF    │ ────────────────► │   HF    │
//!  │         │ ◄──────────────── │         │
//!  └─────────┘  hf_timeout       └─────────┘
//!       │
//!       └──── enter_low_voltage() ────► LowVoltage
//! ```
//!
//! ## Timing
//!
//! | Mode       | Publish interval            | Source field                       |
//! |------------|-----------------------------|------------------------------------|
//! | HF         | `high_frequency_vitals_update_rate` | default 10 s             |
//! | LF         | `low_frequency_report_interval`     | default 8 h              |
//! | LowVoltage | `low_frequency_report_interval`     | same as LF, reduced load |

use crate::application_data::RoamConfig;
use crate::control::immobilizer::LAST_ACCELEROMETER_INTERRUPT;
use elevate_characteristics::core::OperatingMode;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;
use embassy_time::{Duration, Instant, Timer};

/// The current publish mode, updated by the scheduler on every transition.
/// Read by the system status logger.
pub static CURRENT_MODE: Mutex<CriticalSectionRawMutex, OperatingMode> =
    Mutex::new(OperatingMode::HF);

pub struct Scheduler {
    mode: OperatingMode,
    /// How long to sleep between HF publish cycles.
    hf_interval: Duration,
    /// How long without motion before falling back from HF to LF.
    hf_timeout: Duration,
    /// Full LF publish interval (also used for LowVoltage).
    lf_interval: Duration,
    /// When HF mode was last entered. Used to prevent an immediate LF transition
    /// on boot when no accelerometer interrupt has fired yet.
    hf_entered_at: Instant,
}

impl Scheduler {
    pub fn new(config: &RoamConfig) -> Self {
        Self {
            mode: OperatingMode::HF,
            hf_interval: Duration::from_secs(config.high_frequency_vitals_update_rate as u64),
            hf_timeout: Duration::from_secs(config.high_frequency_trigger_timeout as u64),
            lf_interval: Duration::from_secs(config.low_frequency_report_interval as u64),
            hf_entered_at: Instant::now(),
        }
    }

    /// Force an immediate transition to HF mode (e.g. ignition-on event).
    pub async fn enter_hf(&mut self) {
        if !matches!(self.mode, OperatingMode::HF) {
            defmt::info!("Scheduler: → HF");
            self.mode = OperatingMode::HF;
            self.hf_entered_at = Instant::now();
            *CURRENT_MODE.lock().await = OperatingMode::HF;
        }
    }

    /// Transition to LowVoltage mode (caller monitors battery level).
    pub async fn enter_low_voltage(&mut self) {
        defmt::info!("Scheduler: → LowVoltage");
        self.mode = OperatingMode::LowVoltage;
        *CURRENT_MODE.lock().await = OperatingMode::LowVoltage;
    }

    /// Sleep until the next publish cycle is due, then return the current mode.
    ///
    /// **HF**: sleeps `hf_interval`, then checks `LAST_ACCELEROMETER_INTERRUPT`
    /// and falls back to LF if the vehicle has been stationary for `hf_timeout`.
    ///
    /// **LF / LowVoltage**: sleeps up to `lf_interval`, waking every
    /// `hf_interval` to poll for motion. Switches to HF immediately on motion.
    pub async fn wait_for_next_cycle(&mut self) -> OperatingMode {
        match self.mode {
            OperatingMode::HF => {
                Timer::after(self.hf_interval).await;
                if !self.has_recent_motion().await {
                    defmt::info!(
                        "Scheduler: no motion for {:?}s → LF",
                        self.hf_timeout.as_secs()
                    );
                    self.mode = OperatingMode::LF;
                    *CURRENT_MODE.lock().await = OperatingMode::LF;
                }
            }
            OperatingMode::LF | OperatingMode::LowVoltage => {
                let deadline = Instant::now() + self.lf_interval;
                loop {
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    let sleep = if remaining < self.hf_interval {
                        remaining
                    } else {
                        self.hf_interval
                    };
                    Timer::after(sleep).await;

                    if self.has_recent_motion().await {
                        defmt::info!("Scheduler: motion detected → HF");
                        self.mode = OperatingMode::HF;
                        self.hf_entered_at = Instant::now();
                        *CURRENT_MODE.lock().await = OperatingMode::HF;
                        break;
                    }

                    if Instant::now() >= deadline {
                        break;
                    }
                }
            }
        }

        self.mode
    }

    async fn has_recent_motion(&self) -> bool {
        let now = Instant::now();
        // Treat entering HF as implicit motion: don't allow an LF transition
        // until hf_timeout has elapsed since we entered HF. Without this,
        // a cold boot with no accelerometer interrupt drops to LF after the
        // very first hf_interval regardless of hf_timeout.
        if now.duration_since(self.hf_entered_at) < self.hf_timeout {
            return true;
        }
        match *LAST_ACCELEROMETER_INTERRUPT.lock().await {
            Some(t) => now.duration_since(t) <= self.hf_timeout,
            None => false,
        }
    }
}
