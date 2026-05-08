//! # Telemetry Context
//!
//! Bundles the resources needed by the telemetry service (Publisher, SMS handler).
//!
//! ## Ownership Model
//!
//! `TelemetryContext` is created once in `main` from port-specific hardware and
//! passed **by value** into [`start_business_logic`].  It is then owned by the
//! `publisher_loop` for its entire lifetime.  This ensures the modem is never
//! shared across tasks without explicit synchronisation.

use bsp::comms::CellularModem;
use heapless::String;

/// Context for the telemetry service.
///
/// # Fields
///
/// - `modem` — The cellular modem driver, implementing [`CellularModem`].
/// - `url`   — The Elevate Cloud MQTT/TCP endpoint, up to 38 bytes.
pub struct TelemetryContext<M: CellularModem> {
    pub modem: M,
    /// Endpoint URL for the Elevate cloud broker.
    /// Format: `"mqtt.elevate.example.com"` (no scheme, no port).
    pub url: String<38>,
}

impl<M: CellularModem> TelemetryContext<M> {
    pub fn new(modem: M, url: String<38>) -> Self {
        Self { modem, url }
    }
}
