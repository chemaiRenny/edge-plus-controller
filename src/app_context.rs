//! # App Context
//!
//! Bundles the globally-shared, non-hardware resources needed by both the
//! telemetry and control services: persistent storage, OTA bank tracking, and
//! provisioning identity.
//!
//! ## Ownership Model
//!
//! `AppContext` is created once in `main`, then passed **by value** into
//! [`start_business_logic`][crate::start_business_logic]. It is then owned
//! for its full lifetime by the publisher loop.
//!
//! ## Generic Parameter
//!
//! | Parameter | Bound                                        | Description                   |
//! |-----------|----------------------------------------------|-------------------------------|
//! | `S`       | `AppStorage<ApplicationData>`                | Platform flash storage driver |

use crate::application_data::ApplicationData;
use bsp::storage::AppStorage;
use elevate_characteristics::core::ApplicationBank;
use memory_layout::provisioning::ProvisionInfo;

/// Global application context — resources shared across service loops.
pub struct AppContext<S: AppStorage<ApplicationData>> {
    /// Platform flash storage for [`ApplicationData`].
    pub storage: S,

    /// The firmware bank that is currently executing.
    ///
    /// Used by the publisher to include in `CoreVitals` telemetry and by the
    /// OTA handler to know which bank to write the next image to.
    pub active_bank: ApplicationBank,

    /// Factory-provisioned device identity (device ID, PSK, cloud URL).
    ///
    /// `Some` on the ESP32-S3 production build (read from SPI flash at boot).
    /// `None` on simulation and STM32 builds where no provisioning flash exists.
    pub provisioning_info: Option<ProvisionInfo>,

    /// OTA handler — initialised at boot to mark the current bank as good and
    /// held for the publisher to drive OTA chunk writes during a cloud session.
    ///
    /// Only present on the ESP32-S3 build where `esp_hal_ota` is available.
    #[cfg(any(feature = "port-esp32s3", feature = "port-esp32c3"))]
    pub ota: Option<elevate_firmware_esp::ota::OtaHandler>,

    /// Dedicated storage instance for OTA state persistence.
    ///
    /// Separate from `storage` so `OtaHandler::handle_ota_payload` can receive
    /// a `&mut ApplicationStorage<ApplicationData>` while `storage` is
    /// simultaneously used for app-data reads/writes.
    ///
    /// Both instances share the same underlying SPI flash hardware.
    #[cfg(any(feature = "port-esp32s3", feature = "port-esp32c3"))]
    pub ota_storage: Option<elevate_firmware_esp::storage::ApplicationStorage<ApplicationData>>,
}

impl<S: AppStorage<ApplicationData>> AppContext<S> {
    /// Construct a new `AppContext`.
    ///
    /// # Arguments
    ///
    /// - `storage`           — Initialised platform storage handle.
    /// - `active_bank`       — The bank that booted (used for OTA targeting).
    /// - `provisioning_info` — Factory provisioning data; `None` on sim/STM32.
    pub fn new(
        storage: S,
        active_bank: ApplicationBank,
        provisioning_info: Option<ProvisionInfo>,
    ) -> Self {
        Self {
            storage,
            active_bank,
            provisioning_info,
            #[cfg(any(feature = "port-esp32s3", feature = "port-esp32c3"))]
            ota: None,
            #[cfg(any(feature = "port-esp32s3", feature = "port-esp32c3"))]
            ota_storage: None,
        }
    }

    /// Attach the OTA handler and its dedicated storage (ESP32-S3 only).
    ///
    /// Call this after `OtaHandler::new().await` succeeds, immediately before
    /// passing `AppContext` to `start_business_logic`.
    #[cfg(any(feature = "port-esp32s3", feature = "port-esp32c3"))]
    pub fn with_ota(
        mut self,
        ota: elevate_firmware_esp::ota::OtaHandler,
        ota_storage: elevate_firmware_esp::storage::ApplicationStorage<ApplicationData>,
    ) -> Self {
        self.ota = Some(ota);
        self.ota_storage = Some(ota_storage);
        self
    }
}
