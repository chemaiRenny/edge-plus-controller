//! LIS2DH12 accelerometer driver, shared across all ESP32 boards.

use bsp::motion::{AccelEvent, Accelerometer, HarshEvent, HarshEventKind};
use embassy_time::{Duration, Instant, Timer};
use esp_hal::Async;
use esp_hal::gpio::Input;
use esp_hal::i2c::master::I2c;
use lis2dh12::{Aoi6d, asynch::Lis2dh12 as Lis2dh12Driver};

/// Accelerometer driver shared across all ESP32 boards.
///
/// Wraps the LIS2DH12 connected via I²C with its interrupt line on a
/// GPIO input. The inner driver is `Option` because LIS2DH12 initialisation
/// can fail (see `init_hardware` for diagnostics and known causes); when
/// `None`, `wait_for_event` parks the task indefinitely so the rest of the
/// system continues normally.
///
/// # Harsh-Driving Thresholds (factory defaults)
///
/// | Event        | Axis        | Threshold |
/// |--------------|-------------|-----------|
/// | Acceleration | Longitudinal| 300 mg    |
/// | Braking      | Longitudinal| 400 mg    |
/// | Cornering    | Lateral     | 350 mg    |
///
/// Thresholds can be updated at runtime via `ApplicationData::harsh_driving`
/// and written to flash to survive reboots.
pub struct EspAccel {
    pub(crate) inner:          Option<Lis2dh12Driver<I2c<'static, Async>>>,
    pub(crate) int_pin:        Input<'static>,
    /// Timestamp of the last handled interrupt, used for the 10 ms debounce.
    pub(crate) last_interrupt: Instant,
}

impl EspAccel {
    /// Construct the accelerometer driver.
    ///
    /// `inner` is `None` when the LIS2DH12 failed to initialise at boot;
    /// the driver still compiles and the task will block silently.
    pub fn new(
        inner:   Option<Lis2dh12Driver<I2c<'static, Async>>>,
        int_pin: Input<'static>,
    ) -> Self {
        Self { inner, int_pin, last_interrupt: Instant::MIN }
    }
}

impl Accelerometer for EspAccel {
    type Error = ();

    async fn wait_for_event(&mut self) -> Result<AccelEvent, ()> {
        let Some(inner) = self.inner.as_mut() else {
            // Sensor absent — park indefinitely rather than spinning or
            // returning errors that would disrupt the scheduler loop.
            core::future::pending::<()>().await;
            unreachable!()
        };

        // Debounce: give the sensor at least 10 ms after the last event before
        // we re-arm. Can't use wait_for_rising_edge — with a latched interrupt
        // the pin may already be HIGH at startup, so we'd wait forever.
        Timer::at(self.last_interrupt + Duration::from_millis(10)).await;
        self.int_pin.wait_for_high().await;

        self.last_interrupt = Instant::now();

        let raw = inner.accel_raw().await.map_err(|_| ())?;

        // Clear the latched INT1 source so the pin de-asserts.
        let _ = inner.int1().get_src().await;

        // Re-configure interrupt after every read (recommended by LIS2DH12 datasheet).
        {
            let mut int1 = inner.int1();
            let _ = int1.set_mode(Aoi6d::Or).await;
            let _ = int1.enable_high((true, true, true)).await;
            let _ = int1.set_ths(0x10).await;
            let _ = int1.set_duration(0x00).await;
        }

        // Normal mode ±2g: 10-bit values left-justified in a 16-bit register.
        // Sensitivity = 4 mg/digit → right-shift by 6 to get the 10-bit value.
        const LSB_G: f32 = 4.0 / 1000.0;
        let x_g = ((raw.x >> 6) as f32) * LSB_G;
        let y_g = ((raw.y >> 6) as f32) * LSB_G;

        // Board orientation: Y-axis is longitudinal (braking / acceleration),
        // X-axis is lateral (cornering).
        let longitudinal_g = y_g.abs();
        let lateral_g      = x_g.abs();

        const ACCEL_G:  f32 = 0.30;
        const BRAKE_G:  f32 = 0.40;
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
