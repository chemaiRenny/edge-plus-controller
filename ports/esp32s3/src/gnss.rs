use bsp::gnss::{GnssFix, GnssReceiver};
use lc760z::Lc760z;

/// Concrete GNSS driver for the ESP32-S3.
///
/// Wraps the LC760z NMEA module on UART1 of the roam-edge-xl a4c board.
/// `get_fix` blocks until the module delivers a valid RMC+GGA pair.
pub struct Esp32S3Gnss {
    pub(crate) inner: Lc760z,
}

impl GnssReceiver for Esp32S3Gnss {
    type Error = ();

    async fn get_fix(&mut self) -> Result<GnssFix, ()> {
        let gnss = self.inner.get_gnss().await.map_err(|_| ())?;
        Ok(GnssFix {
            latitude: gnss.latitude,
            longitude: gnss.longitude,
            speed_kmh: gnss.speed,
            altitude_m: gnss.altitude,
            fix_quality: 1,
            hdop: gnss.hdop,
        })
    }
}
