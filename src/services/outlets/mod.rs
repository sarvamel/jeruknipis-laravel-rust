//! Outlets, registers, shifts, and cash.

mod close_shift;
mod create;
mod find;
mod integration;
mod open_register;
mod open_shift;
mod record_cash;
mod set_outlet_active;
mod set_register_active;

use crate::error::{JerukError, JerukResult};
use crate::models::{Outlet, Register, Shift};

/// Creates outlets and registers and runs shifts.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outlets;

impl Outlets {
    /// An outlet service with no state.
    pub fn new() -> Self {
        Self
    }
}

pub(crate) async fn outlet(id: i64) -> JerukResult<Outlet> {
    Outlet::query()
        .filter(Outlet::id.eq(id))
        .first()
        .await?
        .ok_or(JerukError::OutletNotFound(id))
}

pub(crate) async fn lock_register(id: i64) -> JerukResult<Register> {
    Register::query()
        .filter(Register::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(JerukError::RegisterNotFound(id))
}

pub(crate) async fn lock_shift(id: i64) -> JerukResult<Shift> {
    Shift::query()
        .filter(Shift::id.eq(id))
        .lock_for_update()
        .first()
        .await?
        .ok_or(JerukError::ShiftNotFound(id))
}
