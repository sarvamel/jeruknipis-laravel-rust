/// The values needed to create an outlet.
#[derive(Clone, Debug)]
pub struct NewOutlet {
    /// The stable outlet key.
    pub key: String,
    /// The display name.
    pub name: String,
    /// The IANA timezone name.
    pub timezone: String,
    /// The three-letter currency code.
    pub currency: String,
    /// The default tax rate in basis points.
    pub tax_rate_bps: i64,
    /// The default service charge in basis points.
    pub service_charge_bps: i64,
    /// Whether the outlet starts active.
    pub active: bool,
}

impl NewOutlet {
    /// An active outlet with no tax or service charge.
    pub fn new(
        key: impl Into<String>,
        name: impl Into<String>,
        timezone: impl Into<String>,
        currency: impl Into<String>,
    ) -> Self {
        Self {
            key: key.into(),
            name: name.into(),
            timezone: timezone.into(),
            currency: currency.into(),
            tax_rate_bps: 0,
            service_charge_bps: 0,
            active: true,
        }
    }

    /// Set the default tax rate in basis points.
    pub fn tax_rate_bps(mut self, rate: i64) -> Self {
        self.tax_rate_bps = rate;
        self
    }

    /// Set the default service charge in basis points.
    pub fn service_charge_bps(mut self, rate: i64) -> Self {
        self.service_charge_bps = rate;
        self
    }

    /// Set whether the outlet starts active.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
}
