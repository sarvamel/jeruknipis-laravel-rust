use crate::error::JerukResult;
use crate::models::{CashMovement, Outlet, Register, Shift};

use super::Outlets;

impl Outlets {
    /// Finds an outlet by ID.
    pub async fn find_outlet(&self, outlet_id: i64) -> JerukResult<Option<Outlet>> {
        Ok(Outlet::query().filter(Outlet::id.eq(outlet_id)).first().await?)
    }

    /// Lists the registers of an outlet in creation order.
    pub async fn registers(&self, outlet_id: i64) -> JerukResult<Vec<Register>> {
        Ok(Register::query()
            .filter(Register::outlet_id.eq(outlet_id))
            .order_by(Register::id)
            .get()
            .await?)
    }

    /// Finds a register by ID.
    pub async fn find_register(&self, register_id: i64) -> JerukResult<Option<Register>> {
        Ok(Register::query().filter(Register::id.eq(register_id)).first().await?)
    }

    /// Finds a shift by ID.
    pub async fn find_shift(&self, shift_id: i64) -> JerukResult<Option<Shift>> {
        Ok(Shift::query().filter(Shift::id.eq(shift_id)).first().await?)
    }

    /// Lists the cash movements of a shift in write order.
    pub async fn cash_movements(&self, shift_id: i64) -> JerukResult<Vec<CashMovement>> {
        Ok(CashMovement::query()
            .filter(CashMovement::shift_id.eq(shift_id))
            .order_by(CashMovement::id)
            .get()
            .await?)
    }
}
