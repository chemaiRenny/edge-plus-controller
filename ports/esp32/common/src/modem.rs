//! EG915U cellular modem driver, shared across all ESP32 boards.

use bsp::comms::{CellularModem, ReceivedSms, SimStatus, SmsHandler};
use eg915u::modem::{Modem, SmsStream as Eg915uSmsStream};
use elevate_firmware_esp::modem::ModemPins;

// ─── Modem ────────────────────────────────────────────────────────────────────

/// Cellular modem driver shared across all ESP32 boards.
///
/// Wraps an `eg915u::modem::Modem` backed by the EG915U LTE module connected
/// via UART. The UART and pin assignments are board-specific; see each chip
/// port's `init_hardware` for the concrete wiring.
pub struct EspModem {
    inner: Modem<'static, ModemPins>,
}

impl EspModem {
    pub fn new(inner: Modem<'static, ModemPins>) -> Self {
        Self { inner }
    }
}

impl CellularModem for EspModem {
    type Error = ();
    type TcpStream = eg915u::tcp::TcpStream<'static>;

    async fn activate(&mut self) -> Result<(), ()> {
        self.inner.activate().await.map_err(|_| ())
    }

    async fn deactivate(&mut self) -> Result<(), ()> {
        self.inner.deactivate().await;
        Ok(())
    }

    async fn reset(&mut self) -> Result<(), ()> {
        self.inner.reset().await;
        Ok(())
    }

    fn set_apn(&mut self, apn: &str) {
        self.inner.set_apn(apn.into());
    }

    async fn wait_for_registration(&mut self) -> Result<(), ()> {
        self.inner.wait_for_registration().await.map_err(|_| ())
    }

    async fn send_sms(&mut self, number: &str, message: &str) -> Result<(), ()> {
        self.inner.send_sms(number, message).await.map_err(|_| ())
    }

    async fn check_sim_status(&mut self) -> Result<SimStatus, ()> {
        match self.inner.query_iccid().await {
            Ok(_)  => Ok(SimStatus::Ready),
            Err(_) => Ok(SimStatus::NotDetected),
        }
    }

    async fn connect_tcp(
        &mut self,
        host: &str,
        port: u16,
    ) -> Result<eg915u::tcp::TcpStream<'static>, ()> {
        self.inner.connect_tcp(host, port).await.map_err(|_| ())
    }

    async fn get_timestamp(&mut self) -> Result<i64, ()> {
        Err(())
    }

    async fn get_imei(&mut self) -> Option<heapless::String<16>> {
        self.inner.query_imei().await.ok()
    }

    async fn sync_ntp(&mut self, server: &str, _timeout_secs: Option<u32>) -> Result<(), ()> {
        self.inner.sync_ntp(server.into(), None).await.map_err(|_| ())
    }
}

// ─── SMS Stream ───────────────────────────────────────────────────────────────

/// Independent SMS receive/reply handle shared across all ESP32 boards.
///
/// Shares the EG915U's internal `CommandRunner` (async mutex) with
/// [`EspModem`], so both can run concurrently without an external lock.
/// Obtained by calling `modem_inner.get_sms_stream()` during `init_hardware`.
pub struct EspSmsStream {
    inner: Eg915uSmsStream<'static>,
}

impl EspSmsStream {
    pub fn new(inner: Eg915uSmsStream<'static>) -> Self {
        Self { inner }
    }
}

impl SmsHandler for EspSmsStream {
    type Error = ();

    async fn wait_for_sms(&mut self) -> Result<ReceivedSms, ()> {
        let sms = self.inner.read_sms().await.map_err(|_| ())?;
        Ok(ReceivedSms {
            sender:  sms.sender,
            message: sms.message,
        })
    }

    async fn send_sms(&mut self, to: &str, message: &str) -> Result<(), ()> {
        self.inner.send_sms(to, message).await.map_err(|_| ())
    }
}
