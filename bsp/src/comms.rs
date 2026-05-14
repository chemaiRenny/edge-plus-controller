//! # Cellular Modem Abstraction
//!
//! Defines the `CellularModem` and `SmsHandler` traits for cellular connectivity.
//!
//! ## Design Notes
//!
//! `CellularModem` covers lifecycle (activate/deactivate) and data (TCP, SMS send).
//! `SmsHandler` is a *separate*, independently-ownable handle for inbound SMS.
//!
//! On the ESP32-S3 the EG915U driver splits these at init time:
//! `Modem::get_sms_stream()` returns an `SmsStream` that shares an internal
//! `CommandRunner` (async mutex) with the main modem handle. Both can run
//! concurrently — AT commands are serialised by the shared lock, so no external
//! `Mutex` is required.
//!
//! On platforms without a modem (`NullSmsStream`) the inbound future idles via
//! `core::future::pending()`.

use core::future::Future;
use embedded_io_async::{Read, Write};
use heapless::String;

// ─── SIM Status ───────────────────────────────────────────────────────────────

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

// ─── ReceivedSms ─────────────────────────────────────────────────────────────

/// An inbound SMS message received by the modem.
#[derive(Clone)]
pub struct ReceivedSms {
    /// E.164 sender number (max 20 chars).
    pub sender: String<20>,
    /// Message body (max 160 chars).
    pub message: String<160>,
}

// ─── SmsHandler ──────────────────────────────────────────────────────────────

/// A dedicated handle for receiving and replying to inbound SMS messages.
///
/// Deliberately separate from [`CellularModem`] so the SMS loop can own this
/// handle independently and run concurrently with the telemetry publisher,
/// which owns the modem. On the ESP32-S3 the underlying AT command channel is
/// shared and internally serialised; no external lock is needed.
pub trait SmsHandler {
    type Error;

    /// Block until an inbound SMS arrives, read it, and return it.
    ///
    /// Implementations must not busy-wait. On ports with no modem this future
    /// never resolves — callers should `join` it with other work.
    fn wait_for_sms(&mut self) -> impl Future<Output = Result<ReceivedSms, Self::Error>>;

    /// Send an SMS reply to `to` with body `message`.
    fn send_sms(
        &mut self,
        to: &str,
        message: &str,
    ) -> impl Future<Output = Result<(), Self::Error>>;
}

// ─── NullSmsStream ───────────────────────────────────────────────────────────

/// No-op [`SmsHandler`] for platforms with no modem (STM32, simulation).
///
/// `wait_for_sms` idles forever — the SMS loop parks harmlessly without burning
/// CPU. `send_sms` succeeds immediately (no hardware to call).
pub struct NullSmsStream;

impl SmsHandler for NullSmsStream {
    type Error = core::convert::Infallible;

    async fn wait_for_sms(&mut self) -> Result<ReceivedSms, Self::Error> {
        core::future::pending().await
    }

    async fn send_sms(&mut self, _to: &str, _message: &str) -> Result<(), Self::Error> {
        Ok(())
    }
}

// ─── NullTcpStream ────────────────────────────────────────────────────────────

/// A TCP stream type for ports that have no real cellular connectivity.
///
/// Never actually instantiated — `connect_tcp` always returns `Err` on those
/// ports. Exists only to satisfy the `type TcpStream` associated type bound.
pub struct NullTcpStream;

impl embedded_io_async::ErrorType for NullTcpStream {
    type Error = core::convert::Infallible;
}

impl Read for NullTcpStream {
    async fn read(&mut self, _buf: &mut [u8]) -> Result<usize, Self::Error> {
        unreachable!("NullTcpStream is never instantiated")
    }
}

impl Write for NullTcpStream {
    async fn write(&mut self, _buf: &[u8]) -> Result<usize, Self::Error> {
        unreachable!("NullTcpStream is never instantiated")
    }
}

// ─── CellularModem ────────────────────────────────────────────────────────────

/// Abstract interface for a cellular modem (lifecycle + data plane).
///
/// Inbound SMS is handled by the separately-owned [`SmsHandler`] so the SMS
/// loop can run concurrently with the telemetry publisher.
pub trait CellularModem {
    type Error;

    /// Concrete TCP stream type returned by [`connect_tcp`][Self::connect_tcp].
    ///
    /// Ports without connectivity should set this to [`NullTcpStream`] and
    /// return `Err` from `connect_tcp`.
    type TcpStream: Read + Write;

    /// Power on and register to the cellular network.
    fn activate(&mut self) -> impl Future<Output = Result<(), Self::Error>>;

    /// Gracefully power down the modem and release all resources.
    fn deactivate(&mut self) -> impl Future<Output = Result<(), Self::Error>>;

    /// Hard reset the modem to guarantee a cold boot.
    fn reset(&mut self) -> impl Future<Output = Result<(), Self::Error>>;

    /// Set the Access Point Name (APN) for data connections.
    fn set_apn(&mut self, apn: &str);

    /// Block until the modem is registered on a network (2G/4G).
    fn wait_for_registration(&mut self) -> impl Future<Output = Result<(), Self::Error>>;

    /// Send an outbound SMS to the given E.164 number.
    fn send_sms(
        &mut self,
        number: &str,
        message: &str,
    ) -> impl Future<Output = Result<(), Self::Error>>;

    /// Query whether the SIM card is present and accepted.
    fn check_sim_status(&mut self) -> impl Future<Output = Result<SimStatus, Self::Error>>;

    /// Open a raw TCP connection to `host:port`.
    ///
    /// On ports with no modem this always returns `Err`.
    fn connect_tcp(
        &mut self,
        host: &str,
        port: u16,
    ) -> impl Future<Output = Result<Self::TcpStream, Self::Error>>;

    /// Return the current wall-clock time as a Unix timestamp (seconds since
    /// 1970-01-01T00:00:00Z) via an AT CCLK command.
    ///
    /// Returns `Err` on ports with no modem or when the modem clock is not
    /// synchronised.
    fn get_timestamp(&mut self) -> impl Future<Output = Result<i64, Self::Error>>;

    /// Query the modem's IMEI (15-digit ASCII string).
    ///
    /// Returns `None` on platforms with no modem or when the query fails.
    fn get_imei(&mut self) -> impl Future<Output = Option<heapless::String<16>>> {
        async { None }
    }

    /// Synchronise the modem's internal clock via NTP.
    ///
    /// `server` is the NTP hostname (e.g. `"pool.ntp.org"`).
    /// `timeout_secs` optionally overrides the modem's default NTP timeout.
    ///
    /// Implementations that do not support NTP may return `Ok(())` immediately.
    fn sync_ntp(
        &mut self,
        server: &str,
        timeout_secs: Option<u32>,
    ) -> impl Future<Output = Result<(), Self::Error>> {
        let _ = (server, timeout_secs);
        async { Ok(()) }
    }
}
