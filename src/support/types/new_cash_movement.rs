use crate::models::CashMovementKind;

/// The values needed to record a cash movement.
#[derive(Clone, Debug)]
pub struct NewCashMovement {
    /// Why cash entered or left.
    pub kind: CashMovementKind,
    /// The signed amount in minor units.
    pub amount: i64,
    /// An external reference.
    pub reference: Option<String>,
}

impl NewCashMovement {
    /// A movement of `amount` minor units.
    pub fn new(kind: CashMovementKind, amount: i64) -> Self {
        Self {
            kind,
            amount,
            reference: None,
        }
    }

    /// Attach an external reference.
    pub fn reference(mut self, reference: impl Into<String>) -> Self {
        self.reference = Some(reference.into());
        self
    }
}
