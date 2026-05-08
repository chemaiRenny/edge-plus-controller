//! # Control Context
//!
//! Bundles the resources needed by the control service (VCU service, Immobilizer).
//!
//! ## Ownership Model
//!
//! `ControlContext` is created once in `main` from port-specific hardware and
//! passed **by value** into [`start_business_logic`].  It is then owned by the
//! `vcu_loop` for its entire lifetime, ensuring exclusive access to the CAN bus
//! and IO pins without runtime locking.

use bsp::can::CanBus;
use bsp::io::VcuIo;

/// Context for the control service.
///
/// # Fields
///
/// - `can_bus` — The CAN bus driver, implementing [`CanBus`].
/// - `io`      — The VCU IO driver, implementing [`VcuIo`].
pub struct ControlContext<C: CanBus, I: VcuIo> {
    pub can_bus: C,
    pub io: I,
}

impl<C: CanBus, I: VcuIo> ControlContext<C, I> {
    pub fn new(can_bus: C, io: I) -> Self {
        Self { can_bus, io }
    }
}
