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

pub mod accel_task;
pub mod client;
pub mod gnss_state;
pub mod gnss_task;
pub mod publisher;
pub mod scheduler;
pub mod sms;
pub mod system_log;
pub mod telemetry_context;
