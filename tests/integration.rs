//! Contract test for the consumer integration surface.

mod common;

use jeruknipis_laravel::{
    HasOutlet, HasRegister, HasShift, NewOutlet, NewRegister, OpenShift, OutletId, Outlets, RegisterId, ShiftId,
};
use laravel::Application;
use salakbali_laravel::{ContactKind, Contacts, NewContact};

struct ConsumerOrder {
    outlet_id: Option<i64>,
    register_id: Option<i64>,
    shift_id: Option<i64>,
}

impl HasOutlet for ConsumerOrder {
    fn outlet_id(&self) -> Option<OutletId> {
        self.outlet_id.map(OutletId::new)
    }
}

impl HasRegister for ConsumerOrder {
    fn register_id(&self) -> Option<RegisterId> {
        self.register_id.map(RegisterId::new)
    }
}

impl HasShift for ConsumerOrder {
    fn shift_id(&self) -> Option<ShiftId> {
        self.shift_id.map(ShiftId::new)
    }
}

#[laravel::test(app = common::create)]
async fn resolves_outlet_register_and_shift(_app: Application) -> laravel::Result<()> {
    let outlet = Outlets::new()
        .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR"))
        .await?;
    let register = Outlets::new()
        .open_register(outlet.id, NewRegister::new("front", "Front"))
        .await?;
    let staff = Contacts::new()
        .create(NewContact::new(ContactKind::Staff, "Ayu"))
        .await?;
    let shift = Outlets::new()
        .open_shift(OpenShift::new("shift-1", outlet.id, register.id, staff.id, 100_000))
        .await?;

    let order = ConsumerOrder {
        outlet_id: Some(outlet.id),
        register_id: Some(register.id),
        shift_id: Some(shift.id),
    };

    assert_eq!(Outlets::new().outlet_for(&order).await?.expect("outlet").id, outlet.id);
    assert_eq!(
        Outlets::new().register_for(&order).await?.expect("register").id,
        register.id
    );
    assert_eq!(Outlets::new().shift_for(&order).await?.expect("shift").id, shift.id);
    assert_eq!(
        Outlets::new()
            .find_shift_by_id(ShiftId::new(shift.id))
            .await?
            .expect("shift by typed ID")
            .id,
        shift.id
    );

    Ok(())
}

#[laravel::test(app = common::create)]
async fn loads_several_outlets_by_typed_id(_app: Application) -> laravel::Result<()> {
    let first = Outlets::new()
        .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR"))
        .await?;
    let second = Outlets::new()
        .create(NewOutlet::new("senopati", "Senopati", "Asia/Jakarta", "IDR"))
        .await?;

    let outlets = Outlets::new()
        .outlets_by_ids(&[OutletId::new(first.id), OutletId::new(second.id)])
        .await?;

    assert_eq!(outlets.len(), 2);

    Ok(())
}
