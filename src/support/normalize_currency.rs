use dukupalembang_laravel::Currency;

use crate::error::{JerukError, JerukResult};

pub(crate) fn normalize_currency(value: &str) -> JerukResult<String> {
    let currency = Currency::new(value.trim(), 0).map_err(|error| JerukError::InvalidCurrency {
        currency: value.to_owned(),
        reason: error.to_string(),
    })?;

    Ok(currency.code().to_owned())
}
