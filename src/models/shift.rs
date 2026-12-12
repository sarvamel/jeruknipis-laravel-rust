use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Whether a shift still accepts cash movements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ShiftStatus {
    /// The shift accepts cash movements.
    Open,
    /// The shift is closed and its cash is counted.
    Closed,
}

impl ShiftStatus {
    /// The name stored in the `status` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
        }
    }
}

/// One staffed period on one register.
#[model(table = "jeruknipis_shifts")]
pub struct Shift {
    /// The primary key.
    pub id: i64,
    /// The stable shift key.
    pub key: String,
    /// The outlet that owns the shift.
    pub outlet_id: i64,
    /// The register the shift runs on.
    pub register_id: i64,
    /// The staff contact who runs the shift.
    pub staff_contact_id: i64,
    /// The current state.
    #[default]
    pub status: ShiftStatus,
    /// When the shift opened.
    pub opened_at: Timestamp,
    /// When the shift closed.
    pub closed_at: Option<Timestamp>,
    /// The cash present when the shift opened.
    pub opening_float: i64,
    /// The cash expected from the float and movements.
    pub expected_cash: i64,
    /// The cash counted when the shift closed.
    pub counted_cash: Option<i64>,
    /// The counted cash minus the expected cash.
    pub difference: Option<i64>,
    /// When the shift was created.
    pub created_at: Timestamp,
    /// When the shift was last updated.
    pub updated_at: Timestamp,
}
