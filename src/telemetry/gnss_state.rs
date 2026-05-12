//! # Shared GNSS State
//!
//! A process-wide singleton holding the most recent GNSS fix.
//!
//! Written by [`super::gnss_task::gnss_loop`] and read by:
//! - The publisher (to include `GeoLocation` in telemetry).
//! - The immobilizer safety gate (speed check before engaging relay).

use bsp::gnss::GnssFix;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::mutex::Mutex;

/// The most recent valid GNSS fix.
///
/// `None` until the first fix arrives after boot. The GNSS task updates
/// this every time `GnssReceiver::get_fix()` returns successfully.
pub static LAST_GNSS: Mutex<CriticalSectionRawMutex, Option<GnssFix>> = Mutex::new(None);
