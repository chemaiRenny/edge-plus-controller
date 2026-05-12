//! # CAN Bus Abstraction
//!
//! Defines the `CanBus` trait and the platform-agnostic `CanFrame` type.
//!
//! ## Design Notes
//!
//! The `CanFrame` uses a fixed-size `[u8; 8]` payload, which matches the maximum
//! data length for classic CAN 2.0. The `dlc` field indicates how many bytes are
//! actually populated.
//!
//! Implementations in `ports/` convert between this type and platform-specific
//! frame types (e.g. `embassy_stm32::can::Frame`, ESP32 TWAI frames).

use core::future::Future;

/// A platform-agnostic representation of a CAN 2.0 frame.
#[derive(Clone, Debug)]
pub struct CanFrame {
    /// CAN arbitration ID (11-bit standard or 29-bit extended).
    pub id: u32,
    /// True if `id` is a 29-bit extended ID, false for 11-bit standard.
    pub is_extended: bool,
    /// True for a Remote Transmission Request (RTR) frame; false for a data frame.
    pub is_remote: bool,
    /// Frame payload (up to 8 bytes for classic CAN).
    pub data: [u8; 8],
    /// Data Length Code — number of valid bytes in `data`.
    pub dlc: usize,
}

/// Abstract interface for a CAN bus peripheral.
///
/// Both `send` and `receive` are async to support non-blocking drivers
/// backed by DMA or interrupt-driven peripherals.
pub trait CanBus {
    type Error;

    /// Transmit a CAN frame onto the bus.
    fn send(&self, frame: CanFrame) -> impl Future<Output = Result<(), Self::Error>>;

    /// Block until a CAN frame is received, then return it.
    fn receive(&self) -> impl Future<Output = Result<CanFrame, Self::Error>>;
}
