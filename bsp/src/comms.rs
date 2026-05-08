//! # Cellular Modem Abstraction
//!
//! Defines the `CellularModem` trait for cellular connectivity.
//!
//! ## Design Notes
//!
//! This trait intentionally exposes only the operations the core application
//! needs. Low-level AT commands, modem state machines, and registration logic
//! live inside the concrete port implementations (e.g. the SIM7000 or EG915U
//! drivers in `ports/esp32s3`).
//!
//! New capabilities (TCP streams, GNSS, NTP sync) should be added here as the
//! application grows, keeping the interface minimal and testable.

use core::future::Future;

/// SIM card status reported by [`CellularModem::check_sim_status`].
#[derive(Clone, Copy, PartialEq)]
pub enum SimStatus {
    /// SIM is present and accepted by the network.
    Ready,
    /// SIM card is absent or not readable.
    ///
    /// When `NotDetected`, the immobilizer will lock via
    /// `LockReason::SimCardNotDetected` after the configured grace period.
    NotDetected,
}

/// Abstract interface for a cellular modem.
pub trait CellularModem {
    type Error;

    /// Power on and register to the cellular network.
    fn activate(&mut self) -> impl Future<Output = Result<(), Self::Error>>;

    /// Gracefully power down the modem and release all resources.
    fn deactivate(&mut self) -> impl Future<Output = Result<(), Self::Error>>;

    /// Block until the modem is registered on a network (2G/4G).
    fn wait_for_registration(&mut self) -> impl Future<Output = Result<(), Self::Error>>;

    /// Send an SMS to the given E.164 number with the given text body.
    fn send_sms(&mut self, number: &str, message: &str) -> impl Future<Output = Result<(), Self::Error>>;

    /// Query whether the SIM card is present and accepted.
    ///
    /// Called periodically by the publisher to drive `SimCardNotDetected` locking.
    /// Implementations issue AT+CIMI or AT+CCID and return `SimStatus::NotDetected`
    /// if the modem reports no SIM.
    fn check_sim_status(&mut self) -> impl Future<Output = Result<SimStatus, Self::Error>>;
}
