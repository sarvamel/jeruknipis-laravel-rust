use crate::error::JerukResult;
use crate::integration::{HasOutlet, HasRegister, HasShift, OutletId, RegisterId, ShiftId};
use crate::models::{Outlet, Register, Shift};

use super::Outlets;

impl Outlets {
    /// Finds an outlet by typed ID.
    pub async fn find_outlet_by_id(&self, id: OutletId) -> JerukResult<Option<Outlet>> {
        self.find_outlet(id.get()).await
    }

    /// Looks up the outlet a consumer model refers to.
    pub async fn outlet_for(&self, owner: &impl HasOutlet) -> JerukResult<Option<Outlet>> {
        match owner.outlet_id() {
            Some(id) => self.find_outlet_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Finds a register by typed ID.
    pub async fn find_register_by_id(&self, id: RegisterId) -> JerukResult<Option<Register>> {
        self.find_register(id.get()).await
    }

    /// Looks up the register a consumer model refers to.
    pub async fn register_for(&self, owner: &impl HasRegister) -> JerukResult<Option<Register>> {
        match owner.register_id() {
            Some(id) => self.find_register_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Finds a shift by typed ID.
    pub async fn find_shift_by_id(&self, id: ShiftId) -> JerukResult<Option<Shift>> {
        self.find_shift(id.get()).await
    }

    /// Looks up the shift a consumer model refers to.
    pub async fn shift_for(&self, owner: &impl HasShift) -> JerukResult<Option<Shift>> {
        match owner.shift_id() {
            Some(id) => self.find_shift_by_id(id).await,
            None => Ok(None),
        }
    }

    /// Loads several outlets in one query.
    pub async fn outlets_by_ids(&self, ids: &[OutletId]) -> JerukResult<Vec<Outlet>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Outlet::query()
            .filter(Outlet::id.is_in(raw))
            .order_by(Outlet::id)
            .get()
            .await?)
    }

    /// Loads several registers in one query.
    pub async fn registers_by_ids(&self, ids: &[RegisterId]) -> JerukResult<Vec<Register>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Register::query()
            .filter(Register::id.is_in(raw))
            .order_by(Register::id)
            .get()
            .await?)
    }

    /// Loads several shifts in one query.
    pub async fn shifts_by_ids(&self, ids: &[ShiftId]) -> JerukResult<Vec<Shift>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }

        let raw: Vec<i64> = ids.iter().map(|id| id.get()).collect();

        Ok(Shift::query()
            .filter(Shift::id.is_in(raw))
            .order_by(Shift::id)
            .get()
            .await?)
    }
}
