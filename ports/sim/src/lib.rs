//! # Linux Simulation Port (`ports/sim`)
//!
//! Provides mock implementations of every BSP trait, allowing the core
//! application logic to compile and run on a standard Linux host without
//! any embedded hardware attached.
//!
//! ## When to Use
//!
//! Use this port during:
//! - Development on a laptop / CI machine
//! - Host-based integration tests (`cargo test --features port-sim`)
//! - Fuzzing or stress-testing the business logic
//!
//! ## Limitations
//!
//! The mock implementations return hardcoded values and never actually interact
//! with real hardware. They are only suitable for verifying the *logic*, not
//! the *timing* or *electrical behaviour* of the system.

use bsp::can::{CanBus, CanFrame};
use bsp::comms::{CellularModem, SimStatus};
use bsp::io::VcuIo;

// ─── Modem ────────────────────────────────────────────────────────────────────

/// A no-op modem for simulation.
///
/// All operations succeed immediately without touching any hardware.
pub struct SimModem;

impl CellularModem for SimModem {
    type Error = core::convert::Infallible;

    async fn activate(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn deactivate(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn wait_for_registration(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn send_sms(&mut self, _number: &str, _message: &str) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn check_sim_status(&mut self) -> Result<SimStatus, Self::Error> {
        // Simulation always reports SIM as ready.
        Ok(SimStatus::Ready)
    }
}

// ─── CAN Bus ──────────────────────────────────────────────────────────────────

/// A no-op CAN bus for simulation.
///
/// `receive` blocks indefinitely (pending future). `send` succeeds immediately.
/// In real tests, replace this with a channel-backed implementation.
pub struct SimCanBus;

impl CanBus for SimCanBus {
    type Error = core::convert::Infallible;

    async fn send(&self, _frame: CanFrame) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn receive(&self) -> Result<CanFrame, Self::Error> {
        // In simulation, park the task — nothing will ever arrive unless
        // the test injects frames via a different mechanism.
        core::future::pending().await
    }
}

// ─── VCU IO ───────────────────────────────────────────────────────────────────

/// A mock VCU IO driver for simulation.
///
/// Returns sensible defaults: ignition off, not locked, no tamper detected.
pub struct SimVcuIo {
    pub immobilized: bool,
}

impl Default for SimVcuIo {
    fn default() -> Self {
        Self { immobilized: false }
    }
}

impl VcuIo for SimVcuIo {
    type Error = core::convert::Infallible;

    async fn ignition(&self) -> Result<bool, Self::Error> {
        Ok(false)
    }

    async fn lock(&self) -> Result<bool, Self::Error> {
        Ok(self.immobilized)
    }

    async fn tamper_box(&self) -> Result<bool, Self::Error> {
        Ok(false)
    }

    async fn tamper_connector(&self) -> Result<bool, Self::Error> {
        Ok(false)
    }

    async fn set_immobilizer(&mut self, active: bool) -> Result<(), Self::Error> {
        self.immobilized = active;
        Ok(())
    }
}

// ─── Factory ──────────────────────────────────────────────────────────────────

/// Bundle of all simulated hardware contexts, ready to pass to the core services.
pub struct SimHardware {
    pub modem: SimModem,
    pub can_bus: SimCanBus,
    pub vcu_io: SimVcuIo,
}

/// Initialise the simulation hardware bundle.
///
/// Returns owned instances of every mock peripheral. The caller is responsible
/// for extracting them into the appropriate contexts before starting the core
/// business logic.
pub fn init_hardware() -> SimHardware {
    SimHardware {
        modem: SimModem,
        can_bus: SimCanBus,
        vcu_io: SimVcuIo::default(),
    }
}
