use bsp::storage::AppStorage;
use elevate_firmware_esp::storage::ApplicationStorage;
use memory_layout::provisioning::ProvisionInfo;
use msgpck_rs::{MsgPack, MsgUnpack};

/// ESP32-S3 flash storage backend.
///
/// Wraps [`elevate_firmware_esp::storage::ApplicationStorage`] which reads and
/// writes msgpack-encoded data to a dedicated SPI flash partition on the
/// roam-edge-xl PCB.
pub struct Esp32Storage<T: MsgPack + for<'a> MsgUnpack<'a> + Default>(ApplicationStorage<T>);

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> Esp32Storage<T> {
    pub fn new() -> Self {
        Self(ApplicationStorage::new())
    }

    pub fn read_provision_info(&mut self) -> Option<ProvisionInfo> {
        self.0.read_provision_info()
    }
}

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> Default for Esp32Storage<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> AppStorage<T> for Esp32Storage<T> {
    type Error = ();

    fn read_application_data(&mut self) -> Result<T, ()> {
        self.0.read_application_data().or_else(|_| Ok(T::default()))
    }

    fn write_application_data(&mut self, data: &T) -> Result<(), ()> {
        self.0.write_application_data(data).map_err(|_| ())
    }
}
