use crate::models::{CashMovement, Shift};

/// The closed shift and its cash reconciliation.
#[derive(Clone, Debug)]
pub struct ShiftSummary {
    /// The closed shift.
    pub shift: Shift,
    /// The cash expected from the float and movements.
    pub expected_cash: i64,
    /// The cash counted at closing.
    pub counted_cash: i64,
    /// The counted cash minus the expected cash.
    pub difference: i64,
    /// The movements that produced the expected cash.
    pub movements: Vec<CashMovement>,
}
