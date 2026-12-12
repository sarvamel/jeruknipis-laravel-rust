use laravel::model::model;
use laravel::time::Timestamp;

/// A cash drawer inside an outlet.
#[model(table = "jeruknipis_registers")]
pub struct Register {
    /// The primary key.
    pub id: i64,
    /// The outlet that owns the register.
    pub outlet_id: i64,
    /// The key, unique within the outlet.
    pub key: String,
    /// The display name.
    pub name: String,
    /// Whether the register accepts new shifts.
    #[default]
    pub active: bool,
    /// When the register was created.
    pub created_at: Timestamp,
    /// When the register was last updated.
    pub updated_at: Timestamp,
}
