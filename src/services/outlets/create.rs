use laravel::model::create;

use crate::error::{JerukError, JerukResult};
use crate::models::Outlet;
use crate::support::{NewOutlet, normalize_currency, normalize_key, normalize_name, normalize_timezone, rate};

use super::Outlets;

impl Outlets {
    /// Creates an outlet.
    ///
    /// The key is unique across all outlets. Rates are basis points between
    /// zero and 10,000.
    pub async fn create(&self, input: NewOutlet) -> JerukResult<Outlet> {
        let key = normalize_key(&input.key)?;
        let name = normalize_name(&input.name)?;
        let timezone = normalize_timezone(&input.timezone)?;
        let currency = normalize_currency(&input.currency)?;
        let tax_rate_bps = rate(input.tax_rate_bps)?;
        let service_charge_bps = rate(input.service_charge_bps)?;

        if Outlet::query().filter(Outlet::key.eq(key.as_str())).exists().await? {
            return Err(JerukError::DuplicateKey { key });
        }

        Ok(create!(Outlet {
            key,
            name,
            timezone,
            currency,
            tax_rate_bps,
            service_charge_bps,
            active: input.active,
            ..
        })
        .await?)
    }
}
