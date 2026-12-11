use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::model::update;

use crate::error::{JerukError, JerukResult};
use crate::models::{CashMovement, ShiftStatus};
use crate::support::{NewCashMovement, amount, normalize_reference};

use super::{Outlets, lock_shift};

impl Outlets {
    /// Records a signed cash movement on an open shift.
    ///
    /// The shift's expected cash increases by the amount. A sale is positive and
    /// a refund, payout, or drop is negative.
    pub async fn record_cash(&self, shift_id: i64, input: NewCashMovement) -> JerukResult<()> {
        let amount = amount(input.amount)?;
        let reference = normalize_reference(input.reference.as_deref())?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<()> {
            let mut shift = lock_shift(shift_id).await?;

            if shift.status != ShiftStatus::Open {
                return Err(JerukError::ShiftClosed(shift.id).into());
            }

            create!(CashMovement {
                shift_id: shift.id,
                kind: input.kind,
                amount,
                reference,
                ..
            })
            .await?;

            update!(shift { expected_cash += amount }).await?;

            Ok(())
        })
        .await;

        crate::error::unpack(outcome)
    }
}
