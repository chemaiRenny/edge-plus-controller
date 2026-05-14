//! Hardware watchdog task, shared across all ESP32 boards.

use esp_hal::peripherals::TIMG0;
use esp_hal::timer::timg::Wdt;

/// Hardware watchdog timeout in seconds.
///
/// [`watchdog_task`] feeds the MWDT0 every 10 seconds.
/// The timeout is 3× the feed interval to absorb Embassy scheduling jitter
/// without firing spuriously.
pub const WATCHDOG_TIMEOUT_SECS: u64 = 30;

/// Dedicated Embassy task that feeds the MWDT0 watchdog every 10 seconds.
///
/// Because Embassy uses **cooperative** scheduling, a deadlocked task (one
/// that never `.await`s) starves the entire executor. The MWDT will fire
/// after [`WATCHDOG_TIMEOUT_SECS`] and reset the chip regardless of which
/// task is hung — providing a last-resort safety net.
///
/// # Usage
///
/// Spawn exactly **once** during hardware initialisation, after enabling the
/// watchdog:
///
/// ```rust,ignore
/// let mut wdt = timg0.wdt;
/// wdt.set_timeout(MwdtStage::Stage0, Duration::from_secs(WATCHDOG_TIMEOUT_SECS));
/// wdt.enable();
/// spawner.must_spawn(watchdog_task(wdt));
/// ```
#[embassy_executor::task]
pub async fn watchdog_task(mut wdt: Wdt<TIMG0<'static>>) {
    defmt::info!(
        "Watchdog: started (timeout {}s, feed every 10s)",
        WATCHDOG_TIMEOUT_SECS
    );
    loop {
        wdt.feed();
        embassy_time::Timer::after_secs(10).await;
    }
}
