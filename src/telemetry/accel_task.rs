use bsp::motion::{AccelEvent, Accelerometer};
use crate::control::immobilizer::LAST_ACCELEROMETER_INTERRUPT;
use embassy_time::{Duration, Instant, Timer};

pub async fn accel_loop(mut accel: impl Accelerometer) -> ! {
    loop {
        match accel.wait_for_event().await {
            Ok(AccelEvent::Motion) => {
                *LAST_ACCELEROMETER_INTERRUPT.lock().await = Some(Instant::now());
                defmt::debug!("Accel: motion");
            }
            Ok(AccelEvent::Harsh(event)) => {
                *LAST_ACCELEROMETER_INTERRUPT.lock().await = Some(Instant::now());
                defmt::info!(
                    "Accel: harsh event long={=f32}g lat={=f32}g",
                    event.longitudinal_g,
                    event.lateral_g,
                );
            }
            Err(_) => {
                defmt::warn!("Accel: read error, retrying in 100ms");
                Timer::after(Duration::from_millis(100)).await;
            }
        }
    }
}
