use crate::error::{JerukError, JerukResult};

pub(crate) fn amount(value: i64) -> JerukResult<i64> {
    if value == 0 {
        return Err(JerukError::InvalidAmount(value));
    }

    Ok(value)
}
