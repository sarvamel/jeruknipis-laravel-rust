use crate::error::{JerukError, JerukResult};

const MAX_NAME_BYTES: usize = 255;

pub(crate) fn normalize_name(value: &str) -> JerukResult<String> {
    let name = value.trim();

    if name.is_empty() || name.len() > MAX_NAME_BYTES {
        return Err(JerukError::InvalidName { name: value.to_owned() });
    }

    Ok(name.to_owned())
}
