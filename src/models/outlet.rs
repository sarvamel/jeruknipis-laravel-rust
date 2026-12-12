use laravel::model::model;
use laravel::time::Timestamp;

/// A place that sells to customers.
#[model(table = "jeruknipis_outlets")]
pub struct Outlet {
    /// The primary key.
    pub id: i64,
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
    /// Whether the outlet accepts new business.
    #[default]
    pub active: bool,
    /// When the outlet was created.
    pub created_at: Timestamp,
    /// When the outlet was last updated.
    pub updated_at: Timestamp,
}
