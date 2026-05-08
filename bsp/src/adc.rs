//! # Battery / Voltage Monitor Abstraction
//!
//! Defines the [`BatteryMonitor`] trait for reading analog voltage levels.
//!
//! The roam-edge-xl PCB monitors two voltages via resistor dividers on the ADC:
//!
//! | Channel  | Source              | Purpose                              |
//! |----------|---------------------|--------------------------------------|
//! | Internal | Backup battery      | Detect low-battery before sleep      |
//! | External | Vehicle supply rail | Detect vehicle power loss / low volts|
//!
//! The [`crate::system::Lifecycle`] operating mode scheduler uses `external_voltage`
//! to transition to [`LowVoltage`] mode when the vehicle battery drops below threshold.

use core::future::Future;

/// Abstract interface for reading supply voltages.
///
/// Both methods return the instantaneous voltage in volts (V).
/// Implementations should sample the ADC and apply the divider ratio internally
/// so callers always receive real-world volts, not raw ADC counts.
pub trait BatteryMonitor {
    type Error;

    /// Read the internal backup battery voltage in volts.
    fn internal_voltage(&mut self) -> impl Future<Output = Result<f32, Self::Error>>;

    /// Read the external vehicle supply voltage in volts.
    ///
    /// Used by the scheduler to detect `LowVoltage` operating mode.
    fn external_voltage(&mut self) -> impl Future<Output = Result<f32, Self::Error>>;
}
