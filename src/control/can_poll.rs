use bsp::can::{CanBus, CanFrame};
use embassy_time::{Duration, Timer};

/// BMS and motor keepalive IDs — same as vcu-firmware `send_rtrs()`.
const BMS_POLL_IDS: [u16; 20] = [
    256, 257, 258, 259, 260, 261, 262, 263, 264, 265, 266, 267, 268, 269, 270, 271, 272, 273, 274,
    275,
];
const MOTOR_KEEPALIVE_ID: u32 = 0x1026105A;

/// Periodic CAN poll loop — runs forever on any platform that has a CAN bus.
///
/// Every 1 second:
/// 1. Sends an empty data frame to each BMS standard-ID (256–275) to request telemetry.
/// 2. Sends an RTR frame to the motor controller extended-ID `0x1026105A` (keepalive).
///
/// Uses `try_send` semantics via the `CanBus` trait: if a frame is dropped due to
/// bus congestion the next 1-second tick will retry. This matches the vcu-firmware
/// `send_rtrs()` task behaviour.
pub async fn can_poll_loop(can: impl CanBus) -> ! {
    loop {
        Timer::after(Duration::from_secs(1)).await;

        for &id in &BMS_POLL_IDS {
            let _ = can
                .send(CanFrame {
                    id: id as u32,
                    is_extended: false,
                    is_remote: false,
                    data: [0u8; 8],
                    dlc: 0,
                })
                .await;
        }

        let _ = can
            .send(CanFrame {
                id: MOTOR_KEEPALIVE_ID,
                is_extended: true,
                is_remote: true,
                data: [0u8; 8],
                dlc: 8,
            })
            .await;
    }
}
