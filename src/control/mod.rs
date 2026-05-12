//! # Control Service Module
//!
//! The control service handles all vehicle-physical concerns:
//! - Parsing incoming CAN frames from the motor controller, BMS, and display
//! - Reading GPIO lines (ignition, tamper, lock state)
//! - Actuating the immobilizer relay in response to cloud lock commands
//!
//! ## Sub-modules
//!
//! | Module            | Purpose                                            |
//! |-------------------|----------------------------------------------------|
//! | `vcu_service`     | Main async loop: CAN ingestion + IO polling        |
//! | `can_logic`       | Pure CAN frame parsing → `SharedVehicleState`      |
//! | `immobilizer`     | Safe-to-lock logic and relay actuation             |
//! | `control_context` | Domain context type bundling CAN + IO resources    |

pub mod can_logic;
pub mod can_poll;
pub mod control_context;
pub mod immobilizer;
pub mod vcu_service;
