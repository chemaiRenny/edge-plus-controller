//! # System Status Logger
//!
//! Logs a concise system snapshot every 5 seconds so operators can monitor
//! device health over a serial terminal without waiting for a full publish cycle.

use crate::control::immobilizer::{LAST_ACCELEROMETER_INTERRUPT, PENDING_LOCK_REQUEST};
use crate::telemetry::gnss_state::LAST_GNSS;
use crate::telemetry::scheduler::CURRENT_MODE;
use elevate_characteristics::core::OperatingMode;
use embassy_time::{Duration, Instant, Timer};

const INTERVAL: Duration = Duration::from_secs(5);

pub async fn system_log_loop() -> ! {
    loop {
        Timer::after(INTERVAL).await;
        log_status().await;
    }
}

async fn log_status() {
    let mode = *CURRENT_MODE.lock().await;
    let gnss = LAST_GNSS.lock().await.clone();
    let motion_secs = LAST_ACCELEROMETER_INTERRUPT
        .lock()
        .await
        .map(|t| Instant::now().duration_since(t).as_secs());
    let locked = PENDING_LOCK_REQUEST.lock().await.unwrap_or(false);

    // defmt::println! omits the log-level prefix and file/line metadata so the
    // box renders cleanly in the serial monitor without path noise on each line.
    // Inner width is 48 chars; each content line is padded to fill exactly that.
    defmt::println!(" ");
    defmt::println!("── System Status ──────────────────────────────────");
    match mode {
        OperatingMode::HF         => defmt::println!("  Publish mode : HF"),
        OperatingMode::LF         => defmt::println!("  Publish mode : LF"),
        OperatingMode::LowVoltage => defmt::println!("  Publish mode : LowVoltage"),
    }
    match gnss {
        Some(fix) if fix.fix_quality > 0 => defmt::println!(
            "  GNSS         : fix={} lat={=f32} lon={=f32} speed={=f32} km/h",
            fix.fix_quality, fix.latitude, fix.longitude, fix.speed_kmh,
        ),
        _ => defmt::println!("  GNSS         : no fix"),
    }
    match motion_secs {
        Some(s) => defmt::println!("  Motion       : last interrupt {=u64} s ago", s),
        None    => defmt::println!("  Motion       : none since boot"),
    }
    defmt::println!("  Immobilizer  : {}", if locked { "LOCKED" } else { "unlocked" });
    defmt::println!("──────────────────────────────────────────────────");
    defmt::println!(" ");
}
