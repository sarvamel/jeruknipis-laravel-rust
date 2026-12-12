use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Which count a cash count row records.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashCountKind {
    /// Cash present when the shift opened.
    Opening,
    /// Cash present when the shift closed.
    Closing,
    /// A count during the shift.
    Spot,
}

impl CashCountKind {
    /// The name stored in the `kind` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Opening => "opening",
            Self::Closing => "closing",
            Self::Spot => "spot",
        }
    }
}

/// One denomination count during a shift.
#[model(table = "jeruknipis_cash_counts")]
pub struct CashCount {
    /// The primary key.
    pub id: i64,
    /// The shift that owns the count.
    pub shift_id: i64,
    /// Which count this row records.
    pub kind: CashCountKind,
    /// The denomination in minor units.
    pub denomination: i64,
    /// How many notes or coins of this denomination.
    pub count: i64,
    /// When the count was recorded.
    pub created_at: Timestamp,
}
