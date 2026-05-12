//! # GNSS Polling Task
//!
//! Drives a [`bsp::gnss::GnssReceiver`] in a loop and publishes each fix to
//! [`super::gnss_state::LAST_GNSS`] for consumption by the publisher and the
//! immobilizer safety gate.
//!
//! The loop is a plain `async fn` rather than an `#[embassy_executor::task]`
//! so it can be generic over any `GnssReceiver` implementation and run inside
//! `embassy_futures::join::join3` alongside the VCU and publisher loops.

use bsp::gnss::GnssReceiver;
use embassy_time::{Duration, Timer};

use super::gnss_state::LAST_GNSS;

/// Poll `gnss` for fixes and write each one to [`LAST_GNSS`].
///
/// Never returns. On error, backs off for 1 second then retries.
/// On platforms without GNSS hardware (sim, STM32), the `NullGnss`
/// implementation never resolves, so this future idles permanently.
pub async fn gnss_loop(mut gnss: impl GnssReceiver) -> ! {
    loop {
        match gnss.get_fix().await {
            Ok(fix) => {
                *LAST_GNSS.lock().await = Some(fix);
            }
            Err(_) => {
                Timer::after(Duration::from_secs(1)).await;
            }
        }
    }
}
