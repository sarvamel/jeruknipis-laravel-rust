use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::time::Timestamp;
use salakbali_laravel::{Contact, ContactKind};

use crate::error::{JerukError, JerukResult};
use crate::models::{Shift, ShiftStatus};
use crate::support::{OpenShift, cash, normalize_key};

use super::{Outlets, lock_register, outlet};

impl Outlets {
    /// Opens a shift on a register.
    ///
    /// A register can have only one open shift. The register row is locked while
    /// the check and the insert run, so two callers cannot both open one.
    pub async fn open_shift(&self, input: OpenShift) -> JerukResult<Shift> {
        let key = normalize_key(&input.key)?;
        let opening_float = cash(input.opening_float)?;

        let outcome = db::transaction(async |_tx: &mut Transaction<'_>| -> laravel::Result<Shift> {
            let outlet = outlet(input.outlet_id).await?;
            let register = lock_register(input.register_id).await?;

            if register.outlet_id != outlet.id {
                return Err(JerukError::RegisterOutletMismatch {
                    register: register.id,
                    expected: outlet.id,
                    actual: register.outlet_id,
                }
                .into());
            }

            if !outlet.active {
                return Err(JerukError::OutletInactive(outlet.id).into());
            }

            if !register.active {
                return Err(JerukError::RegisterInactive(register.id).into());
            }

            let contact = Contact::query()
                .filter(Contact::id.eq(input.staff_contact_id))
                .first()
                .await?
                .ok_or(JerukError::StaffNotFound(input.staff_contact_id))?;

            if contact.kind != ContactKind::Staff {
                return Err(JerukError::NotStaff(contact.id).into());
            }

            if Shift::query().filter(Shift::key.eq(key.as_str())).exists().await? {
                return Err(JerukError::DuplicateKey { key }.into());
            }

            if Shift::query()
                .filter(Shift::register_id.eq(register.id))
                .filter(Shift::status.eq(ShiftStatus::Open))
                .exists()
                .await?
            {
                return Err(JerukError::ShiftAlreadyOpen(register.id).into());
            }

            let now: Timestamp = laravel::now().into();

            create!(Shift {
                key,
                outlet_id: outlet.id,
                register_id: register.id,
                staff_contact_id: contact.id,
                status: ShiftStatus::Open,
                opened_at: now,
                closed_at: None,
                opening_float,
                expected_cash: opening_float,
                counted_cash: None,
                difference: None,
                ..
            })
            .await
        })
        .await;

        crate::error::unpack(outcome)
    }
}
