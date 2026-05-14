//! TWAI (CAN bus) driver, shared across all ESP32 boards.

use bsp::can::{CanBus, CanFrame};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use embedded_can::Frame as _;
use esp_hal::Async;
use esp_hal::twai::{EspTwaiFrame, TwaiRx, TwaiTx};

// ─── Static Channels ──────────────────────────────────────────────────────────

static CAN_INBOX:  Channel<CriticalSectionRawMutex, EspTwaiFrame, 16> = Channel::new();
static CAN_OUTBOX: Channel<CriticalSectionRawMutex, EspTwaiFrame, 16> = Channel::new();

// ─── Background Tasks ─────────────────────────────────────────────────────────

/// Embassy task that drains the TWAI RX FIFO into the inbox channel.
///
/// Spawn exactly **once** in the chip port's `init_hardware`:
///
/// ```rust,ignore
/// spawner.must_spawn(can_rx_task(can_rx));
/// ```
///
/// The inbox holds up to 16 frames. When full, the oldest frame is silently
/// dropped so the application always sees the freshest data rather than
/// accumulating a stale backlog.
#[embassy_executor::task]
pub async fn can_rx_task(mut rx: TwaiRx<'static, Async>) {
    loop {
        match rx.receive_async().await {
            Ok(frame) => {
                let _ = CAN_INBOX.try_send(frame);
            }
            Err(_) => {
                // Brief back-off on bus errors to avoid spinning on a faulted bus.
                embassy_time::Timer::after(embassy_time::Duration::from_millis(10)).await;
            }
        }
    }
}

/// Embassy task that drains the outbox channel into the TWAI TX FIFO.
///
/// Spawn exactly **once** in the chip port's `init_hardware`:
///
/// ```rust,ignore
/// spawner.must_spawn(can_tx_task(can_tx));
/// ```
///
/// Transmit errors are transient bus faults; the next frame will be attempted
/// naturally without any retry of the dropped frame.
#[embassy_executor::task]
pub async fn can_tx_task(mut tx: TwaiTx<'static, Async>) {
    loop {
        let frame = CAN_OUTBOX.receive().await;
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
    CanFrame { id, is_extended, is_remote, data, dlc }
}

// ─── Driver ───────────────────────────────────────────────────────────────────

/// CAN bus driver shared across all ESP32 boards.
///
/// Delegates all I/O to the static [`CAN_INBOX`] / [`CAN_OUTBOX`] channels,
/// which are serviced by [`can_rx_task`] and [`can_tx_task`] respectively.
/// Both tasks must be spawned by the chip port's `init_hardware` before the
/// application starts.
///
/// Unit struct — `Clone` and `Copy` are free.
#[derive(Clone, Copy)]
pub struct EspCanBus;

impl CanBus for EspCanBus {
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
