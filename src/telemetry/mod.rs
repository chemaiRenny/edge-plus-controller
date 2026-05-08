//! # Telemetry Service Module
//!
//! The telemetry service handles all cloud connectivity concerns:
//! - Connecting to the cellular network via the modem
//! - Collecting a telemetry snapshot (GNSS, battery, ignition, odometer…)
//! - Serialising and publishing the snapshot to the Elevate Cloud broker
//! - Handling cloud-originated device requests (lock, reboot, OTA, odometer set)
//! - Sending outbound SMS alerts
//!
//! ## Sub-modules
//!
//! | Module              | Purpose                                           |
//! |---------------------|---------------------------------------------------|
//! | `publisher`         | Main async publishing state machine               |
//! | `sms`               | Outbound SMS alert logic                          |
//! | `telemetry_context` | Domain context type bundling modem + network info |

pub mod publisher;
pub mod sms;
pub mod telemetry_context;
