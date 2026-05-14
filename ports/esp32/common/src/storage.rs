//! Flash storage backend, shared across all ESP32 boards.

use bsp::storage::AppStorage;
use elevate_firmware_esp::storage::ApplicationStorage;
use memory_layout::provisioning::ProvisionInfo;
use msgpck_rs::{MsgPack, MsgUnpack};

/// Flash storage backend shared across all ESP32 boards.
///
/// Wraps [`ApplicationStorage`] which reads and writes msgpack-encoded data
/// to a dedicated SPI flash partition. The partition layout is defined by the
/// `partition-table.csv` for the target PCB; the serialised size of `T` must
/// stay within the `APPLICATION_DATA_LENGTH` budget (4 KiB on the a4c board).
///
/// Reads fall back to `T::default()` on CRC failure or first boot so the
/// application always receives a valid value — never raw flash noise.
pub struct EspStorage<T: MsgPack + for<'a> MsgUnpack<'a> + Default>(ApplicationStorage<T>);

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> EspStorage<T> {
    pub fn new() -> Self {
        Self(ApplicationStorage::new())
    }

    /// Read the provisioning record written by the Roam provisioning tool.
    ///
    /// Returns `None` if no valid provisioning record has been written yet.
    pub fn read_provision_info(&mut self) -> Option<ProvisionInfo> {
        self.0.read_provision_info()
    }
}

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> Default for EspStorage<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: MsgPack + for<'a> MsgUnpack<'a> + Default> AppStorage<T> for EspStorage<T> {
    type Error = ();

    fn read_application_data(&mut self) -> Result<T, ()> {
        self.0.read_application_data().or_else(|_| Ok(T::default()))
    }

    fn write_application_data(&mut self, data: &T) -> Result<(), ()> {
        self.0.write_application_data(data).map_err(|_| ())
    }
}
