//! # Internal Temperature Sensor Abstraction
//!
//! Defines the [`Temperature`] trait for reading the MCU's internal die temperature.
//!
//! On the ESP32-S3 this is backed by the TSENS peripheral (range −10 °C to 80 °C,
//! ±1 °C accuracy per TRM Section 39.4.3). On the STM32 and simulation targets,
//! a stub returning a constant value is sufficient.

use core::future::Future;

/// Abstract interface for a die temperature sensor.
pub trait Temperature {
    type Error;

    /// Read the current die temperature in degrees Celsius.
    fn read_celsius(&mut self) -> impl Future<Output = Result<f32, Self::Error>>;
}
