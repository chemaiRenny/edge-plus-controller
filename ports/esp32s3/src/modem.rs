use bsp::comms::{CellularModem, ReceivedSms, SimStatus, SmsHandler};
use eg915u::modem::{Modem, SmsStream as Eg915uSmsStream};
use elevate_firmware_esp::modem::ModemPins;

// ─── Modem ────────────────────────────────────────────────────────────────────

/// Concrete modem driver binding for the ESP32-S3.
///
/// Wraps an `eg915u::modem::Modem` backed by the EG915U LTE module connected
/// via UART0 on the roam-edge-xl a4c board.
pub struct Esp32S3Modem {
    inner: Modem<'static, ModemPins>,
}

impl Esp32S3Modem {
    pub(crate) fn new(inner: Modem<'static, ModemPins>) -> Self {
        Self { inner }
    }
}

impl CellularModem for Esp32S3Modem {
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
            Ok(_) => Ok(SimStatus::Ready),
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
        self.inner
            .sync_ntp(server.into(), None)
            .await
            .map_err(|_| ())
    }
}

// ─── SMS Stream ───────────────────────────────────────────────────────────────

/// Independent SMS receive/reply handle for the ESP32-S3.
///
/// Shares the EG915U's internal `CommandRunner` (async mutex) with
/// [`Esp32S3Modem`], so both can run concurrently without an external lock.
pub struct Esp32S3SmsStream {
    inner: Eg915uSmsStream<'static>,
}

impl Esp32S3SmsStream {
    pub(crate) fn new(inner: Eg915uSmsStream<'static>) -> Self {
        Self { inner }
    }
}

impl SmsHandler for Esp32S3SmsStream {
    type Error = ();

    async fn wait_for_sms(&mut self) -> Result<ReceivedSms, ()> {
        let sms = self.inner.read_sms().await.map_err(|_| ())?;
        Ok(ReceivedSms {
            sender: sms.sender,
            message: sms.message,
        })
    }

    async fn send_sms(&mut self, to: &str, message: &str) -> Result<(), ()> {
        self.inner.send_sms(to, message).await.map_err(|_| ())
    }
}
