use laravel::model::create;

use crate::error::{JerukError, JerukResult};
use crate::models::Register;
use crate::support::{NewRegister, normalize_key, normalize_name};

use super::{Outlets, outlet};

impl Outlets {
    /// Creates a register inside an outlet.
    ///
    /// The key is unique within the outlet; another outlet may reuse it.
    pub async fn open_register(&self, outlet_id: i64, input: NewRegister) -> JerukResult<Register> {
        let outlet = outlet(outlet_id).await?;

        if !outlet.active {
            return Err(JerukError::OutletInactive(outlet.id));
        }

        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;

        if Register::query()
            .filter(Register::outlet_id.eq(outlet.id))
            .filter(Register::key.eq(key.as_str()))
            .exists()
            .await?
        {
            return Err(JerukError::DuplicateKey { key });
        }

        Ok(create!(Register {
            outlet_id: outlet.id,
            key,
            name,
            active: input.active,
            ..
        })
        .await?)
    }
}
