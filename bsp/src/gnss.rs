//! # GNSS Receiver Abstraction
//!
//! Defines the [`GnssReceiver`] trait for accessing position and speed data
//! from an external GNSS module (e.g. the LC76Z on the roam-edge-xl PCB).

use core::future::Future;

/// A single GNSS fix — the latest position and velocity snapshot.
///
/// Fields are `0.0` when no fix is available; callers should check
/// `fix_quality > 0` before trusting latitude/longitude.
#[derive(Clone, Copy)]
pub struct GnssFix {
    /// WGS-84 latitude in decimal degrees. Positive = North.
    pub latitude: f32,
    /// WGS-84 longitude in decimal degrees. Positive = East.
    pub longitude: f32,
    /// Ground speed in km/h.
    pub speed_kmh: f32,
    /// Altitude above mean sea level in metres.
    pub altitude_m: f32,
    /// Fix quality indicator: 0 = no fix, 1 = GPS fix, 2 = DGPS.
    pub fix_quality: u8,
    /// Horizontal dilution of precision (lower = better).
    pub hdop: f32,
}

/// Abstract interface for a GNSS receiver.
///
/// `get_fix` suspends until fresh position data is available. Implementations
/// must never busy-wait — they should yield to the executor between NMEA
/// sentence polls or hardware interrupts.
pub trait GnssReceiver {
    type Error;

    /// Wait for the next GNSS fix and return it.
    ///
    /// Returns `Err` if the module fails to respond or the data is corrupt.
    fn get_fix(&mut self) -> impl Future<Output = Result<GnssFix, Self::Error>>;
}

/// No-op GNSS receiver for platforms without GNSS hardware.
///
/// `get_fix` never resolves — the GNSS task loop idles permanently without
/// consuming CPU. Used on STM32 and simulation builds.
pub struct NullGnss;

impl GnssReceiver for NullGnss {
    type Error = core::convert::Infallible;

    async fn get_fix(&mut self) -> Result<GnssFix, Self::Error> {
        core::future::pending().await
    }
}
