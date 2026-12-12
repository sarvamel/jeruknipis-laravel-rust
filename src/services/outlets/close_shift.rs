use laravel::db::{self, Transaction};
use laravel::model::update;
use laravel::time::Timestamp;

use crate::error::{JerukError, JerukResult};
use crate::events::ShiftClosed;
use crate::models::{CashMovement, ShiftStatus};
use crate::support::{ShiftSummary, cash};

use super::{Outlets, lock_shift};

impl Outlets {
    /// Closes a shift and reconciles its cash.
    ///
    /// The expected cash is the opening float plus every movement. The caller
    /// checks for unfinished orders before closing, because this package does
    /// not depend on the order package.
    pub async fn close_shift(&self, shift_id: i64, counted_cash: i64) -> JerukResult<ShiftSummary> {
        let counted_cash = cash(counted_cash)?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<ShiftSummary> {
            let mut shift = lock_shift(shift_id).await?;

            if shift.status != ShiftStatus::Open {
                return Err(JerukError::ShiftClosed(shift.id).into());
            }

            let movements = CashMovement::query()
                .filter(CashMovement::shift_id.eq(shift.id))
                .order_by(CashMovement::id)
                .get()
                .await?;

            let mut expected_cash = shift.opening_float;

            for movement in &movements {
                expected_cash = expected_cash
                    .checked_add(movement.amount)
                    .ok_or(JerukError::InvalidAmount(movement.amount))?;
            }

            let difference = counted_cash
                .checked_sub(expected_cash)
                .ok_or(JerukError::InvalidAmount(counted_cash))?;

            let now: Timestamp = laravel::now().into();

            update!(shift {
                status: ShiftStatus::Closed,
                closed_at: Some(now),
                expected_cash: expected_cash,
                counted_cash: Some(counted_cash),
                difference: Some(difference)
            })
            .await?;

            Ok(ShiftSummary {
                shift,
                expected_cash,
                counted_cash,
                difference,
                movements,
            })
        })
        .await;

        let summary = crate::error::unpack(outcome)?;

        ShiftClosed {
            shift_id: summary.shift.id,
            outlet_id: summary.shift.outlet_id,
        }
        .dispatch()
        .await?;

        Ok(summary)
    }
}
