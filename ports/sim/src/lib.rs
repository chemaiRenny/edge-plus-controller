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

// ─── Defmt Global Logger ──────────────────────────────────────────────────────

// Provides the _defmt_* symbols required to link the binary on std targets.
// Output is silently dropped — defmt wire format is binary and needs a
// host-side decoder. Use println! for human-readable sim diagnostics instead.
#[defmt::global_logger]
struct SimLogger;

static TAKEN: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

unsafe impl defmt::Logger for SimLogger {
    fn acquire() {
        while TAKEN
            .compare_exchange(
                false,
                true,
                core::sync::atomic::Ordering::AcqRel,
                core::sync::atomic::Ordering::Acquire,
            )
            .is_err()
        {
            core::hint::spin_loop();
        }
    }
    unsafe fn flush() {}
    unsafe fn release() {
        TAKEN.store(false, core::sync::atomic::Ordering::Release);
    }
    unsafe fn write(_bytes: &[u8]) {}
}

#[export_name = "_defmt_panic"]
unsafe extern "C" fn defmt_panic() -> ! {
    panic!()
}

use bsp::can::{CanBus, CanFrame};
use bsp::comms::{CellularModem, NullSmsStream, NullTcpStream, SimStatus};
use bsp::gnss::NullGnss;
use bsp::io::VcuIo;
use bsp::motion::NullAccelerometer;
use bsp::storage::AppStorage;

// ─── Modem ────────────────────────────────────────────────────────────────────

/// A no-op modem for simulation.
///
/// All operations succeed immediately without touching any hardware.
pub struct SimModem;

impl CellularModem for SimModem {
    type Error = ();
    type TcpStream = NullTcpStream;

    async fn activate(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn deactivate(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn reset(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    fn set_apn(&mut self, _apn: &str) {}

    async fn wait_for_registration(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn send_sms(&mut self, _number: &str, _message: &str) -> Result<(), Self::Error> {
        Ok(())
    }

    async fn check_sim_status(&mut self) -> Result<SimStatus, Self::Error> {
        Ok(SimStatus::Ready)
    }

    async fn connect_tcp(&mut self, _host: &str, _port: u16) -> Result<NullTcpStream, ()> {
        Err(())
    }

    async fn get_timestamp(&mut self) -> Result<i64, ()> {
        Err(())
    }
}

// ─── CAN Bus ──────────────────────────────────────────────────────────────────

/// A no-op CAN bus for simulation.
///
/// `receive` parks the task indefinitely. `send` succeeds immediately.
/// In real tests, replace this with a channel-backed implementation.
#[derive(Clone, Copy)]
pub struct SimCanBus;

impl CanBus for SimCanBus {
    // () implements defmt::Format, satisfying the start_business_logic bound.
    type Error = ();

    async fn send(&self, _frame: CanFrame) -> Result<(), ()> {
        Ok(())
    }

    async fn receive(&self) -> Result<CanFrame, ()> {
        // Park the task — nothing will arrive unless a test injects frames.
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
    // () implements defmt::Format, satisfying the start_business_logic bound.
    type Error = ();

    async fn ignition(&self) -> Result<bool, ()> {
        Ok(false)
    }

    async fn lock(&self) -> Result<bool, ()> {
        Ok(self.immobilized)
    }

    async fn tamper_box(&self) -> Result<bool, ()> {
        Ok(false)
    }

    async fn tamper_connector(&self) -> Result<bool, ()> {
        Ok(false)
    }

    async fn set_immobilizer(&mut self, active: bool) -> Result<(), ()> {
        self.immobilized = active;
        Ok(())
    }
}

// ─── Storage ──────────────────────────────────────────────────────────────────

/// In-memory application storage for simulation.
///
/// Data is never persisted to disk — it lives only for the duration of the
/// process. Reads return the last written value, or `T::default()` if nothing
/// has been written yet.
pub struct SimStorage<T>(Option<T>);

impl<T> Default for SimStorage<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: Default + Clone> AppStorage<T> for SimStorage<T> {
    type Error = core::convert::Infallible;

    fn read_application_data(&mut self) -> Result<T, Self::Error> {
        Ok(self.0.clone().unwrap_or_default())
    }

    fn write_application_data(&mut self, data: &T) -> Result<(), Self::Error> {
        self.0 = Some(data.clone());
        Ok(())
    }
}

// ─── Factory ──────────────────────────────────────────────────────────────────

/// Bundle of all simulated hardware contexts, ready to pass to the core services.
pub struct SimHardware {
    pub modem: SimModem,
    pub sms: NullSmsStream,
    pub can_bus: SimCanBus,
    pub vcu_io: SimVcuIo,
    pub gnss: NullGnss,
    pub accel: NullAccelerometer,
}

/// Initialise the simulation hardware bundle.
pub fn init_hardware() -> SimHardware {
    SimHardware {
        modem: SimModem,
        sms: NullSmsStream,
        can_bus: SimCanBus,
        vcu_io: SimVcuIo::default(),
        gnss: NullGnss,
        accel: NullAccelerometer,
    }
}
