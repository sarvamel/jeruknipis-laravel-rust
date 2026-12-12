use crate::error::{JerukError, JerukResult};

const MAX_TIMEZONE_BYTES: usize = 64;

pub(crate) fn normalize_timezone(value: &str) -> JerukResult<String> {
    let timezone = value.trim();

    if timezone.is_empty() || timezone.len() > MAX_TIMEZONE_BYTES || timezone.chars().any(char::is_whitespace) {
        return Err(JerukError::InvalidTimezone {
            timezone: value.to_owned(),
        });
    }

    Ok(timezone.to_owned())
}
