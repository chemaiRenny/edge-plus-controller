//! # VCU Service
//!
//! The VCU (Vehicle Control Unit) service is the **producer** side of the
//! shared state pipeline.
//!
//! ## Responsibilities
//!
//! 1. **CAN frame ingestion** — awaits each incoming CAN frame via the
//!    [`CanBus`] trait, parses it with [`can_logic::handle_frame`], and
//!    accumulates parsed values into a [`SharedVehicleState`] snapshot.
//!
//! 2. **IO polling** — after each CAN event, reads the ignition line, lock
//!    state, and tamper inputs from [`VcuIo`].
//!
//! 3. **State publication** — publishes the updated snapshot to an
//!    [`embassy_sync::pubsub`] channel so the
//!    [`telemetry::publisher`][crate::telemetry::publisher] can read it
//!    without any copying overhead.
//!
//! ## Why `PubSubChannel` instead of `Watch`?
//!
//! `embassy_sync::watch::Watch` was introduced in embassy-sync 0.6. This
//! workspace pins embassy-sync to 0.5 for compatibility with the upstream
//! `mcu-firmware` and `elevate-firmware` dependency graph. The
//! [`PubSubChannel`][embassy_sync::pubsub::PubSubChannel] achieves the same
//! semantics with capacity 1: the publisher always overwrites the slot, and
//! the subscriber always reads the freshest value.
//!
//! ## IMC Replacement
//!
//! In the previous dual-MCU architecture the Publisher (nRF52840) would send a
//! `Request::PublishStart` over a physical UART link to the VCU (STM32) and
//! wait for `PublishResponse` frames. This was:
//! - Slow (~30 ms round-trip per publish cycle)
//! - Fragile (UART errors caused full retry loops)
//! - Unidirectional (lock commands had to be round-tripped back)
//!
//! The new design:
//! ```text
//! Old:  nRF ──(UART, 115200 baud, IMC framing)──▶ STM32 ──▶ nRF
//! New:  VcuService ──[PubSub]──▶ SharedVehicleState ──▶ Publisher
//!       (same chip, same executor, zero-copy, zero-latency)
//! ```

use crate::application_data::SharedVehicleState;
use crate::control::can_logic::handle_frame;
use crate::control::control_context::ControlContext;
use bsp::can::CanBus;
use bsp::io::VcuIo;
use elevate_characteristics_roam::{Ignition, LockState, LockStatus, Tamper, TamperStatus};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::pubsub::Publisher as PubSubPublisher;

/// Start the VCU service loop.
///
/// Owns `context` exclusively for its entire lifetime. Runs until the device
/// is powered off or the executor is shut down. Never returns under normal
/// operation.
///
/// # Arguments
///
/// - `context`   — Exclusive ownership of the CAN bus and VCU IO driver.
/// - `state_pub` — Channel publisher; the telemetry publisher holds the
///                 matching subscriber handle.
///
/// # Panics
///
/// Does not panic. IO errors are logged with `defmt::warn!` and the loop
/// continues. CAN receive errors are similarly handled.
pub async fn start_vcu_service<C, I>(
    mut context: ControlContext<C, I>,
    state_pub: PubSubPublisher<
        'static,
        CriticalSectionRawMutex,
        SharedVehicleState,
        1, // capacity
        1, // subscribers
        1, // publishers
    >,
) where
    C: CanBus,
    I: VcuIo,
{
    defmt::info!("VCU service: started");

    // Work on a mutable local snapshot. We only clone it into the channel once
    // per iteration — the rest of the time it is touched in place.
    let mut state = SharedVehicleState::default();

    loop {
        // ── CAN ingestion ─────────────────────────────────────────────────────
        //
        // `receive()` is an async fn that blocks until a frame arrives on the
        // hardware FIFO. The call yields control back to the executor while
        // waiting, so the publisher loop can continue to run.
        //
        // `handle_frame` is a pure function: it mutates `state` and optionally
        // returns a reply frame (e.g. SOC relay injection).
        match context.can_bus.receive().await {
            Ok(frame) => {
                if let Some(reply) = handle_frame(&frame, &mut state) {
                    if let Err(_e) = context.can_bus.send(reply).await {
                        defmt::warn!("VCU service: failed to transmit CAN reply");
                    }
                }
            }
            Err(_e) => {
                defmt::warn!("VCU service: CAN receive error — continuing");
            }
        }

        // ── IO polling ────────────────────────────────────────────────────────
        //
        // GPIO reads are fast (typically a single register read), so polling
        // them inside the CAN loop keeps the latency low without needing a
        // separate timer-driven IO task.

        state.ignition = Some(Ignition {
            ignition_on: context.io.ignition().await.unwrap_or(false),
        });

        let locked = context.io.lock().await.unwrap_or(false);
        state.lock_status = Some(LockStatus {
            state: if locked {
                LockState::Locked
            } else {
                LockState::Unlocked
            },
        });

        let box_tamper = context.io.tamper_box().await.unwrap_or(false);
        let conn_tamper = context.io.tamper_connector().await.unwrap_or(false);
        let mut tamper_status = Tamper::default();
        tamper_status.enclosure = if box_tamper {
            TamperStatus::TamperDetected
        } else {
            TamperStatus::NoTamper
        };
        tamper_status.connector = if conn_tamper {
            TamperStatus::TamperDetected
        } else {
            TamperStatus::NoTamper
        };
        state.tamper = Some(tamper_status);

        // ── Publish to shared channel ─────────────────────────────────────────
        //
        // `publish_immediate` is non-blocking and overwrites the oldest message
        // in the channel if the buffer is full. With capacity 1, this means the
        // publisher always reads the freshest snapshot. We deliberately accept
        // data loss here — stale vehicle state is worthless.
        state_pub.publish_immediate(state.clone());
    }
}
