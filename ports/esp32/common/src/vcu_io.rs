//! VCU GPIO driver, shared across all ESP32 boards.

use bsp::io::VcuIo;
use esp_hal::gpio::Input;

// ─── Immobilizer relay abstraction ────────────────────────────────────────────

/// Interface over a GPIO-driven immobilizer relay.
///
/// Board crates (e.g. `elevate-board-esp`) provide a concrete `ImmobilizePin`
/// that wraps an `Output<'static>` and an active level. Implement this trait
/// for that type in the chip-specific port crate so [`EspVcuIo`] can drive it
/// without knowing the board crate's internals.
///
/// # How to implement (for a new board)
///
/// ```rust,ignore
/// use ports_esp32_common::ImmobilizeControl;
/// use elevate_board_esp::boards::my_board::ImmobilizePin;
///
/// impl ImmobilizeControl for ImmobilizePin {
///     fn immobilize(&mut self)         { self.immobilize(); }
///     fn mobilize(&mut self)           { self.mobilize(); }
///     fn is_immobilized(&self) -> bool { self.is_immobilized() }
/// }
/// ```
///
/// Then construct `EspVcuIo::new(ignition_pin, immobilize_pin)` in
/// `init_hardware` and include it in the [`EspHardware`](super::EspHardware)
/// bundle.
pub trait ImmobilizeControl {
    /// Activate the immobilizer relay (interrupt the vehicle start circuit).
    fn immobilize(&mut self);
    /// Deactivate the immobilizer relay (restore normal operation).
    fn mobilize(&mut self);
    /// Returns `true` when the relay is currently active (vehicle immobilized).
    fn is_immobilized(&self) -> bool;
}

// ─── Driver ───────────────────────────────────────────────────────────────────

/// VCU GPIO driver shared across all ESP32 boards.
///
/// Generic over `P` (the immobilizer relay type) so each board can provide
/// its own concrete [`ImmobilizeControl`] implementation while sharing all
/// the driver logic in this crate.
///
/// # Tamper inputs
///
/// The tamper inputs (`tamper_box`, `tamper_connector`) are not wired on the
/// current board revision and always return `false`. Wire them up here when a
/// board revision adds the inputs.
pub struct EspVcuIo<P: ImmobilizeControl> {
    pub(crate) ignition:       Input<'static>,
    pub(crate) immobilize_pin: P,
}

impl<P: ImmobilizeControl> EspVcuIo<P> {
    pub fn new(ignition: Input<'static>, immobilize_pin: P) -> Self {
        Self { ignition, immobilize_pin }
    }
}

impl<P: ImmobilizeControl> VcuIo for EspVcuIo<P> {
    type Error = ();

    async fn ignition(&self) -> Result<bool, ()> {
        Ok(self.ignition.is_high())
    }

    async fn lock(&self) -> Result<bool, ()> {
        Ok(self.immobilize_pin.is_immobilized())
    }

    async fn tamper_box(&self) -> Result<bool, ()> {
        Ok(false)
    }

    async fn tamper_connector(&self) -> Result<bool, ()> {
        Ok(false)
    }

    async fn set_immobilizer(&mut self, active: bool) -> Result<(), ()> {
        if active {
            self.immobilize_pin.immobilize();
        } else {
            self.immobilize_pin.mobilize();
        }
        Ok(())
    }
}
