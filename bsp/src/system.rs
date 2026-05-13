//! # System Lifecycle Abstraction
//!
//! Defines the [`Lifecycle`] trait for system-level operations: watchdog feeding
//! and soft resets.
//!
//! ## Watchdog discipline
//!
//! `watchdog_feed` MUST be called by the main business-logic loop on every
//! iteration. Failure to call it within the configured watchdog timeout causes
//! the MCU to reset — this is intentional recovery behaviour for hangs.
//!
//! On ESP32-S3 the Task Watchdog Timer (TWDT) is used. On STM32 and simulation
//! targets a `NullLifecycle` stub is used (no-op feed, panic on reset).

/// Abstract interface for system lifecycle control.
pub trait Lifecycle {
    /// Feed the hardware watchdog timer.
    ///
    /// Must be called periodically (at least every watchdog timeout period).
    /// This method is synchronous and must return immediately — never blocks.
    fn watchdog_feed(&mut self);

    /// Perform a soft system reset.
    ///
    /// This function does not return. On embedded targets it triggers an MCU
    /// reset via the platform watchdog or NVIC. On simulation targets it panics.
    fn reset(&mut self) -> !;
}

/// A no-op lifecycle implementation for simulation and targets without a watchdog.
pub struct NullLifecycle;

impl Lifecycle for NullLifecycle {
    fn watchdog_feed(&mut self) {
        // No-op
    }

    fn reset(&mut self) -> ! {
        panic!("NullLifecycle: soft reset requested");
    }
}
