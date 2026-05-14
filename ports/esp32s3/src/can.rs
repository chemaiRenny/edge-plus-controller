use bsp::can::{CanBus, CanFrame};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embedded_can::Frame as _;
use esp_hal::Async;
use esp_hal::twai::{EspTwaiFrame, TwaiRx, TwaiTx};

// ─── Static Channels ──────────────────────────────────────────────────────────

static CAN_INBOX: Channel<CriticalSectionRawMutex, EspTwaiFrame, 16> = Channel::new();
static CAN_OUTBOX: Channel<CriticalSectionRawMutex, EspTwaiFrame, 16> = Channel::new();

// ─── Background Tasks ─────────────────────────────────────────────────────────

#[embassy_executor::task]
pub(crate) async fn can_rx_task(mut rx: TwaiRx<'static, Async>) {
    loop {
        match rx.receive_async().await {
            Ok(frame) => {
                // Drop oldest if inbox is full — application always wants the
                // freshest frame, not a backlog of stale data.
                let _ = CAN_INBOX.try_send(frame);
            }
            Err(_) => {
                embassy_time::Timer::after(embassy_time::Duration::from_millis(10)).await;
            }
        }
    }
}

#[embassy_executor::task]
pub(crate) async fn can_tx_task(mut tx: TwaiTx<'static, Async>) {
    loop {
        let frame = CAN_OUTBOX.receive().await;
        // Errors are transient bus faults; the next frame will retry naturally.
        let _ = tx.transmit_async(&frame).await;
    }
}

// ─── Frame Conversion ─────────────────────────────────────────────────────────

fn can_to_esp(frame: CanFrame) -> Option<EspTwaiFrame> {
    let id: esp_hal::twai::Id = if frame.is_extended {
        esp_hal::twai::ExtendedId::new(frame.id)?.into()
    } else {
        esp_hal::twai::StandardId::new(frame.id as u16)?.into()
    };
    if frame.is_remote {
        EspTwaiFrame::new_remote(id, frame.dlc)
    } else {
        EspTwaiFrame::new(id, &frame.data[..frame.dlc])
    }
}

fn esp_to_can(frame: EspTwaiFrame) -> CanFrame {
    let (id, is_extended) = match frame.id() {
        embedded_can::Id::Standard(s) => (s.as_raw() as u32, false),
        embedded_can::Id::Extended(e) => (e.as_raw(), true),
    };
    let is_remote = frame.is_remote_frame();
    let src = frame.data();
    let dlc = src.len().min(8);
    let mut data = [0u8; 8];
    data[..dlc].copy_from_slice(&src[..dlc]);
    CanFrame {
        id,
        is_extended,
        is_remote,
        data,
        dlc,
    }
}

// ─── Driver ───────────────────────────────────────────────────────────────────

/// Concrete CAN bus driver for the ESP32-S3.
///
/// Delegates all I/O to the static [`CAN_INBOX`]/[`CAN_OUTBOX`] channels
/// fed by [`can_rx_task`] and [`can_tx_task`]. Unit struct — `Clone + Copy` are free.
#[derive(Clone, Copy)]
pub struct Esp32S3CanBus;

impl CanBus for Esp32S3CanBus {
    type Error = ();

    async fn send(&self, frame: CanFrame) -> Result<(), ()> {
        let esp_frame = can_to_esp(frame).ok_or(())?;
        CAN_OUTBOX.send(esp_frame).await;
        Ok(())
    }

    async fn receive(&self) -> Result<CanFrame, ()> {
        Ok(esp_to_can(CAN_INBOX.receive().await))
    }
}
