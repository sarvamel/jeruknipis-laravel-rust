use laravel::model::update;

use crate::error::{JerukError, JerukResult};
use crate::models::Register;

use super::Outlets;

impl Outlets {
    /// Activates or deactivates a register.
    ///
    /// A deactivated register keeps its history and cannot open new shifts.
    pub async fn set_register_active(&self, register_id: i64, active: bool) -> JerukResult<Register> {
        let mut register = Register::query()
            .filter(Register::id.eq(register_id))
            .first()
            .await?
            .ok_or(JerukError::RegisterNotFound(register_id))?;

        update!(register { active: active }).await?;

        Ok(register)
    }
}
