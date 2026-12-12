use laravel::Enum;
use laravel::model::model;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

/// Why cash entered or left the drawer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CashMovementKind {
    /// A cash sale.
    Sale,
    /// A cash refund.
    Refund,
    /// A cash payout.
    Payout,
    /// A cash drop to the safe.
    Drop,
    /// A float adjustment.
    Float,
}

impl CashMovementKind {
    /// The name stored in the `kind` column.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sale => "sale",
            Self::Refund => "refund",
            Self::Payout => "payout",
            Self::Drop => "drop",
            Self::Float => "float",
        }
    }
}

/// One cash movement on a shift.
#[model(table = "jeruknipis_cash_movements")]
pub struct CashMovement {
    /// The primary key.
    pub id: i64,
    /// The shift the movement belongs to.
    pub shift_id: i64,
    /// Why cash entered or left.
    pub kind: CashMovementKind,
    /// The signed amount in minor units.
    pub amount: i64,
    /// An external reference.
    pub reference: Option<String>,
    /// When the movement was recorded.
    pub created_at: Timestamp,
}
