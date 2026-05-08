//! # Real-Time Clock Abstraction
//!
//! Defines the [`RealTimeClock`] trait for persistent wall-clock time tracking.
//!
//! The RTC is used to maintain time across modem deactivation cycles. When the
//! modem is offline, the publisher loop reads the RTC for timestamps. When the
//! modem comes online, `CellularModem::get_timestamp()` can be used to sync the RTC.
//!
//! On the ESP32-S3, the RTC peripheral retains its value across deep-sleep and
//! light-sleep. On simulation targets a stub returning a fixed date is sufficient.

use core::future::Future;

/// A calendar date-time value.
#[derive(Clone, Copy)]
pub struct RtcDateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

/// Abstract interface for a real-time clock.
pub trait RealTimeClock {
    type Error;

    /// Read the current date and time from the RTC.
    fn get_datetime(&mut self) -> impl Future<Output = Result<RtcDateTime, Self::Error>>;

    /// Set the RTC to the given date and time.
    ///
    /// Called after a successful `CellularModem::get_timestamp()` to sync
    /// the RTC with network time.
    fn set_datetime(&mut self, dt: RtcDateTime) -> impl Future<Output = Result<(), Self::Error>>;
}
