//! LC760z GNSS driver, shared across all ESP32 boards.

use bsp::gnss::{GnssFix, GnssReceiver};
use lc760z::Lc760z;

/// GNSS driver shared across all ESP32 boards.
///
/// Wraps the LC760z NMEA module connected via UART. `get_fix` blocks until
/// the module delivers a valid RMC+GGA pair. The UART assignment is
/// board-specific; see each chip port's `init_hardware` for the wiring.
pub struct EspGnss {
    pub(crate) inner: Lc760z,
}

impl EspGnss {
    pub fn new(inner: Lc760z) -> Self {
        Self { inner }
    }
}

impl GnssReceiver for EspGnss {
    type Error = ();

    async fn get_fix(&mut self) -> Result<GnssFix, ()> {
        let gnss = self.inner.get_gnss().await.map_err(|_| ())?;
        Ok(GnssFix {
            latitude:  gnss.latitude,
            longitude: gnss.longitude,
            speed_kmh: gnss.speed,
            altitude_m: gnss.altitude,
            fix_quality: 1,
            hdop: gnss.hdop,
        })
    }
}
