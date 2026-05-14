use bsp::io::VcuIo;
use elevate_board_esp::boards::a4c::ImmobilizePin;
use esp_hal::gpio::Input;

/// Concrete GPIO driver for the ESP32-S3 VCU IO pins.
///
/// Pin mapping (roam-edge-xl a4c board):
///
/// | Signal      | GPIO | Direction | Active | Notes                    |
/// |-------------|------|-----------|--------|--------------------------|
/// | Ignition ACC| 35   | Input     | High   | ACC line from vehicle    |
/// | Immobilizer | 36   | Output    | Low    | Relay enable (active-low)|
///
/// Tamper inputs are not wired on this board revision.
pub struct Esp32S3VcuIo {
    pub(crate) ignition: Input<'static>,
    pub(crate) immobilize_pin: ImmobilizePin,
}

impl VcuIo for Esp32S3VcuIo {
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
