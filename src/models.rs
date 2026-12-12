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
