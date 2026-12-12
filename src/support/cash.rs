use crate::error::{JerukError, JerukResult};

pub(crate) fn cash(value: i64) -> JerukResult<i64> {
    if value < 0 {
        return Err(JerukError::InvalidAmount(value));
    }

    Ok(value)
}
