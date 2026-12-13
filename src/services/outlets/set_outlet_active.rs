use laravel::model::update;

use crate::error::JerukResult;
use crate::models::Outlet;

use super::{Outlets, outlet};

impl Outlets {
    /// Activates or deactivates an outlet.
    ///
    /// A deactivated outlet keeps its history and cannot receive new registers.
    pub async fn set_outlet_active(&self, outlet_id: i64, active: bool) -> JerukResult<Outlet> {
        let mut outlet = outlet(outlet_id).await?;

        update!(outlet { active: active }).await?;

        Ok(outlet)
    }
}
