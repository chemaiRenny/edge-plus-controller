use bsp::motion::{AccelEvent, Accelerometer, HarshEvent, HarshEventKind};
use esp_hal::Async;
use esp_hal::gpio::Input;
use esp_hal::i2c::master::I2c;
use lis2dh12::asynch::Lis2dh12 as Lis2dh12Driver;

/// Concrete accelerometer driver for the ESP32-S3.
///
/// Wraps the LIS2DH12 connected via I²C0 (SDA=GPIO14, SCL=GPIO15) with its
/// interrupt line on GPIO38. `wait_for_event` waits for INT1 to go high, reads
/// the acceleration vector, and classifies the event as Motion or Harsh.
///
/// Harsh thresholds (default factory values, mg):
/// - Acceleration: 300 mg (0.30 g)
/// - Braking:      400 mg (0.40 g)
/// - Cornering:    350 mg (0.35 g)
pub struct Esp32S3Accel {
    pub(crate) inner: Option<Lis2dh12Driver<I2c<'static, Async>>>,
    pub(crate) int_pin: Input<'static>,
}

impl Accelerometer for Esp32S3Accel {
    type Error = ();

    async fn wait_for_event(&mut self) -> Result<AccelEvent, ()> {
        let Some(inner) = self.inner.as_mut() else {
            core::future::pending::<()>().await;
            unreachable!()
        };

        self.int_pin.wait_for_rising_edge().await;

        let raw = inner.accel_raw().await.map_err(|_| ())?;

        // Clear the latched INT1 source so the pin de-asserts.
        let _ = inner.int1().get_src().await;

        // Normal mode ±2g: 10-bit values left-justified in 16-bit register.
        // Sensitivity = 4 mg/digit (right-shifted by 6).
        const LSB_G: f32 = 4.0 / 1000.0;
        let x_g = ((raw.x >> 6) as f32) * LSB_G;
        let y_g = ((raw.y >> 6) as f32) * LSB_G;

        // Y-axis: longitudinal (braking/acceleration); X-axis: lateral (cornering).
        let longitudinal_g = y_g.abs();
        let lateral_g = x_g.abs();

        const ACCEL_G: f32 = 0.30;
        const BRAKE_G: f32 = 0.40;
        const CORNER_G: f32 = 0.35;

        if lateral_g > CORNER_G {
            return Ok(AccelEvent::Harsh(HarshEvent {
                kind: HarshEventKind::Cornering,
                longitudinal_g,
                lateral_g,
            }));
        }
        if longitudinal_g > BRAKE_G && y_g < 0.0 {
            return Ok(AccelEvent::Harsh(HarshEvent {
                kind: HarshEventKind::Braking,
                longitudinal_g,
                lateral_g,
            }));
        }
        if longitudinal_g > ACCEL_G {
            return Ok(AccelEvent::Harsh(HarshEvent {
                kind: HarshEventKind::Acceleration,
                longitudinal_g,
                lateral_g,
            }));
        }

        Ok(AccelEvent::Motion)
    }
}
