use crate::error::{JerukError, JerukResult};

pub(crate) fn rate(value: i64) -> JerukResult<i64> {
    if !(0..=10_000).contains(&value) {
        return Err(JerukError::InvalidRate { rate: value });
    }

    Ok(value)
}
