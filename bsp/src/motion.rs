//! # Accelerometer / Motion Abstraction
//!
//! Defines the [`Accelerometer`] trait for motion detection and harsh driving events.
//!
//! ## Event model
//!
//! The accelerometer task calls `wait_for_event()` in a loop. Two event kinds:
//!
//! - [`AccelEvent::Motion`] — any acceleration interrupt above the configured
//!   threshold. Used to trigger High-Frequency operating mode and to update
//!   `LAST_ACCELEROMETER_INTERRUPT` in the immobilizer.
//!
//! - [`AccelEvent::Harsh`] — a sustained harsh driving manoeuvre classified by
//!   the on-device detection algorithm. Used for cloud telemetry reporting.
//!
//! ## Hardware
//!
//! On the roam-edge-xl PCB the accelerometer is a LIS2DH12 connected via I²C.
//! The interrupt line is wired to a GPIO input. Concrete implementation lives
//! in `ports/esp32s3` (Phase 9).

use core::future::Future;

/// Classification of a harsh driving event.
#[derive(Clone, Copy)]
pub enum HarshEventKind {
    /// Longitudinal acceleration above threshold (hard take-off).
    Acceleration,
    /// Longitudinal deceleration above threshold (hard braking).
    Braking,
    /// Lateral acceleration above threshold (sharp corner).
    Cornering,
}

/// A detected harsh driving event with measured severity.
#[derive(Clone, Copy)]
pub struct HarshEvent {
    pub kind: HarshEventKind,
    /// Forward/backward acceleration component in units of g.
    pub longitudinal_g: f32,
    /// Left/right acceleration component in units of g.
    pub lateral_g: f32,
}

/// An event produced by the accelerometer.
pub enum AccelEvent {
    /// Motion interrupt fired — device is moving.
    Motion,
    /// A harsh driving manoeuvre was detected.
    Harsh(HarshEvent),
}

/// Abstract interface for the accelerometer and motion detection.
pub trait Accelerometer {
    type Error;

    /// Suspend until the next motion or harsh driving event is available.
    ///
    /// Implementations must not busy-wait. They should `.await` on an
    /// interrupt-driven signal or a channel populated by a background task.
    fn wait_for_event(&mut self) -> impl Future<Output = Result<AccelEvent, Self::Error>>;
}

/// No-op accelerometer for platforms without an accelerometer (STM32, sim).
///
/// `wait_for_event` suspends permanently so `join4` never selects this branch.
pub struct NullAccelerometer;

impl Accelerometer for NullAccelerometer {
    type Error = core::convert::Infallible;

    async fn wait_for_event(&mut self) -> Result<AccelEvent, Self::Error> {
        core::future::pending().await
    }
}
