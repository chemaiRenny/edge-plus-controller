//! # Application Storage Abstraction
//!
//! Defines the [`AppStorage`] trait for persisting application data across
//! reboots and power cycles.
//!
//! ## Why a trait?
//!
//! The ESP32-S3 production build uses `esp-storage` NVS flash. The simulation
//! build uses an in-memory `Option<T>`. The STM32 VCU has no application flash
//! so writes are silently dropped. All three are swappable via this trait without
//! touching any core business logic.
//!
//! ## Port implementations
//!
//! | Port           | Struct            | Backend                          |
//! |----------------|-------------------|----------------------------------|
//! | `port-esp32s3` | `Esp32Storage`    | `esp-storage` SPI flash          |
//! | `port-sim`     | `SimStorage`      | In-memory `Option<T>` (no persist)|
//! | `port-stm32`   | `NullStorage`     | No-op — always returns default   |

/// Abstract interface for reading and writing persistent application data.
///
/// `T` is the application data type (typically
/// `edge_plus_controller::application_data::ApplicationData`). The trait is
/// generic over `T` so implementations in `ports/` do not need to import the
/// application data type directly — they are instantiated with the concrete type
/// by the main crate at compile time.
pub trait AppStorage<T> {
    type Error;

    /// Read the current persistent application data from storage.
    ///
    /// Returns `Err` if the storage medium is unreadable or the stored bytes are
    /// corrupt. Callers should fall back to `T::default()` on error.
    fn read_application_data(&mut self) -> Result<T, Self::Error>;

    /// Persist `data` to storage, overwriting any previously stored value.
    ///
    /// Returns `Err` on flash erase failure, serialisation overflow, or any
    /// other write-time error.
    fn write_application_data(&mut self, data: &T) -> Result<(), Self::Error>;
}
