//! # App Context
//!
//! Bundles the globally-shared, non-hardware resources needed by both the
//! telemetry and control services: persistent storage, OTA, and provisioning.
//!
//! ## Ownership Model
//!
//! `AppContext` is created once in `main`, then passed **by value** into
//! [`start_business_logic`][crate::start_business_logic]. It is then
//! owned for its full lifetime by the publisher loop.
//!
//! ## Generic Parameters
//!
//! | Parameter | Bound                               | Description                          |
//! |-----------|-------------------------------------|--------------------------------------|
//! | `N`       | `bootloader_interface::NvmcProvider`| The on-chip flash driver             |
//! | `SPI`     | *(unconstrained)*                   | Placeholder for future external flash|
//!
//! ## TODO
//!
//! - [ ] Add `OtaHandler` once `ota` is decoupled from nRF deps
//! - [ ] Add `ExternalFlash<SPI>` for OTA chunk storage
//! - [ ] Add `GnssOdometer` behind a `Mutex<CriticalSectionRawMutex, GnssOdometer>`
//!       for odometer persistence from both the publisher and the VCU service

use crate::application_data::Storage;
use bootloader_interface::NvmcProvider;
use elevate_characteristics::core::ApplicationBank;
use memory_layout::provisioning::ProvisionInfo;

/// Global application context — resources shared across service loops.
///
/// Contains everything that must outlive the individual services and that
/// does not belong to a specific hardware driver (flash state, provisioning
/// identity, OTA metadata).
pub struct AppContext<N: NvmcProvider, SPI> {
    /// Provisioning information (device ID, auth key, cloud URL).
    ///
    /// Written once at the factory and stored in a dedicated flash region.
    /// Read-only at runtime.
    pub provisioning_info: ProvisionInfo,

    /// Persistent application data (lock state, asset tracker config, …).
    ///
    /// Serialised to flash via `bootloader_interface::Storage` which handles
    /// CRC checksumming and wear-levelling automatically.
    pub storage: Storage<N>,

    /// The firmware bank that is currently executing.
    ///
    /// Used by the OTA handler to know which bank to write the next image to
    /// and by the publisher to include in `CoreVitals` telemetry.
    pub active_bank: ApplicationBank,

    /// Phantom data reserving the `SPI` type parameter.
    ///
    /// Will be replaced by a concrete `ExternalFlash<SPI>` field once the OTA
    /// pipeline is fully ported away from nRF-specific types.
    _spi: core::marker::PhantomData<SPI>,
}

impl<N: NvmcProvider, SPI> AppContext<N, SPI> {
    /// Construct a new `AppContext`.
    ///
    /// # Arguments
    ///
    /// - `provisioning_info` — Factory-provisioned identity data.
    /// - `storage`           — Initialised flash storage handle.
    /// - `active_bank`       — The bank that booted (used for OTA targeting).
    pub fn new(
        provisioning_info: ProvisionInfo,
        storage: Storage<N>,
        active_bank: ApplicationBank,
    ) -> Self {
        Self {
            provisioning_info,
            storage,
            active_bank,
            _spi: core::marker::PhantomData,
        }
    }
}
