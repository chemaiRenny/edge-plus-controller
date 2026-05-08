//! # Status LED Abstraction
//!
//! Defines the [`StatusIndicators`] trait for controlling the three status LEDs
//! on the roam-edge-xl PCB:
//!
//! | LED   | Signal    | Meaning when On / Blinking                      |
//! |-------|-----------|-------------------------------------------------|
//! | Power | `set_power` | Device is powered and running                 |
//! | Conn  | `set_conn`  | Cellular modem is registered to the network   |
//! | GNSS  | `set_gnss`  | GNSS module has a valid fix                   |
//!
//! ## Design note
//!
//! LED control is **synchronous and fire-and-forget**. There is no async
//! handshake — the caller sets the desired state and returns immediately.
//! The concrete implementation drives the GPIO or signals a background LED task.

/// The desired state of a single LED.
#[derive(Clone, Copy, PartialEq)]
pub enum LedState {
    /// LED is off.
    Off,
    /// LED is on continuously.
    On,
    /// LED blinks at the implementation-defined rate (typically 1 Hz, 50 ms on).
    Blink,
}

/// Abstract interface for the three on-board status LEDs.
pub trait StatusIndicators {
    /// Set the power LED state.
    fn set_power(&mut self, state: LedState);

    /// Set the cellular connectivity LED state.
    fn set_conn(&mut self, state: LedState);

    /// Set the GNSS fix LED state.
    fn set_gnss(&mut self, state: LedState);
}
