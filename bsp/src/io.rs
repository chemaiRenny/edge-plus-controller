//! # Vehicle Control IO Abstraction
//!
//! Defines the `VcuIo` trait for reading and controlling physical hardware pins.
//!
//! ## Responsibilities
//!
//! The VCU IO layer is responsible for:
//! - Reading the ignition line state (ACC pin)
//! - Reading tamper detection inputs (box tamper, connector tamper)
//! - Reading the current lock / immobilizer relay state
//! - Actuating the immobilizer relay
//!
//! ## Design Notes
//!
//! All methods are async to support GPIO expanders or other peripherals that
//! require I2C/SPI reads. On bare GPIO platforms, the implementations simply
//! return `Poll::Ready` immediately.

use core::future::Future;

/// Abstract interface for Vehicle Control Unit physical I/O.
pub trait VcuIo {
    type Error;

    /// Read the ACC/ignition line. Returns `true` when ignition is on.
    fn ignition(&self) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Read the immobilizer relay latch. Returns `true` when locked.
    fn lock(&self) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Read the enclosure tamper input. Returns `true` if tampering detected.
    fn tamper_box(&self) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Read the connector tamper input. Returns `true` if tampering detected.
    fn tamper_connector(&self) -> impl Future<Output = Result<bool, Self::Error>>;

    /// Actuate the immobilizer relay. Pass `true` to lock, `false` to unlock.
    fn set_immobilizer(&mut self, active: bool) -> impl Future<Output = Result<(), Self::Error>>;
}
