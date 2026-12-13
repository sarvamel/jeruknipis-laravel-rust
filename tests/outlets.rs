//! Integration tests for outlets, registers, shifts, and cash.

mod common;

use jeruknipis_laravel::{
    CashMovementKind, JerukError, NewCashMovement, NewOutlet, NewRegister, OpenShift, Outlets, ShiftStatus,
};
use laravel::Application;
use salakbali_laravel::{ContactKind, Contacts, NewContact};

fn outlets() -> Outlets {
    Outlets::new()
}

async fn outlet(key: &str) -> i64 {
    outlets()
        .create(NewOutlet::new(key, key, "Asia/Jakarta", "IDR").tax_rate_bps(1_100))
        .await
        .expect("outlet")
        .id
}

async fn register(outlet_id: i64, key: &str) -> i64 {
    outlets()
        .open_register(outlet_id, NewRegister::new(key, key))
        .await
        .expect("register")
        .id
}

async fn staff() -> i64 {
    Contacts::new()
        .create(NewContact::new(ContactKind::Staff, "Ayu"))
        .await
        .expect("staff")
        .id
}

#[laravel::test(app = common::create)]
async fn opens_one_shift_per_register(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;
    let register_id = register(outlet_id, "front").await;
    let staff_id = staff().await;

    let shift = outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, staff_id, 100_000))
        .await?;

    assert_eq!(shift.status, ShiftStatus::Open);
    assert_eq!(shift.expected_cash, 100_000);
    assert_eq!(shift.opening_float, 100_000);

    let error = outlets()
        .open_shift(OpenShift::new("shift-2", outlet_id, register_id, staff_id, 50_000))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::ShiftAlreadyOpen(_)));

    let second_register = register(outlet_id, "back").await;
    let second = outlets()
        .open_shift(OpenShift::new("shift-3", outlet_id, second_register, staff_id, 50_000))
        .await?;

    assert_eq!(second.status, ShiftStatus::Open);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn reconciles_cash_when_closing(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;
    let register_id = register(outlet_id, "front").await;
    let staff_id = staff().await;

    let shift = outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, staff_id, 100_000))
        .await?;

    outlets()
        .record_cash(
            shift.id,
            NewCashMovement::new(CashMovementKind::Sale, 50_000).reference("order:1"),
        )
        .await?;
    outlets()
        .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Refund, -10_000))
        .await?;
    outlets()
        .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Payout, -5_000))
        .await?;

    let summary = outlets().close_shift(shift.id, 135_000).await?;

    assert_eq!(summary.expected_cash, 135_000);
    assert_eq!(summary.counted_cash, 135_000);
    assert_eq!(summary.difference, 0);
    assert_eq!(summary.movements.len(), 3);
    assert_eq!(summary.shift.status, ShiftStatus::Closed);
    assert_eq!(summary.shift.expected_cash, 135_000);

    let stored = outlets().find_shift(shift.id).await?.expect("shift");

    assert_eq!(stored.status, ShiftStatus::Closed);
    assert_eq!(stored.counted_cash, Some(135_000));
    assert_eq!(stored.difference, Some(0));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn records_a_cash_shortage(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;
    let register_id = register(outlet_id, "front").await;
    let staff_id = staff().await;

    let shift = outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, staff_id, 100_000))
        .await?;

    let summary = outlets().close_shift(shift.id, 99_000).await?;

    assert_eq!(summary.expected_cash, 100_000);
    assert_eq!(summary.difference, -1_000);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_cash_after_closing(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;
    let register_id = register(outlet_id, "front").await;
    let staff_id = staff().await;

    let shift = outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, staff_id, 100_000))
        .await?;

    outlets().close_shift(shift.id, 100_000).await?;

    let error = outlets()
        .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Sale, 10_000))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::ShiftClosed(_)));

    let error = outlets().close_shift(shift.id, 100_000).await.unwrap_err();
    assert!(matches!(error, JerukError::ShiftClosed(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_register_from_another_outlet(_app: Application) -> laravel::Result<()> {
    let kemang = outlet("kemang").await;
    let senopati = outlet("senopati").await;
    let register_id = register(kemang, "front").await;
    let staff_id = staff().await;

    let error = outlets()
        .open_shift(OpenShift::new("shift-1", senopati, register_id, staff_id, 100_000))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::RegisterOutletMismatch { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn rejects_a_non_staff_contact(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;
    let register_id = register(outlet_id, "front").await;
    let customer = Contacts::new()
        .create(NewContact::new(ContactKind::Customer, "Budi"))
        .await?
        .id;

    let error = outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, customer, 100_000))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::NotStaff(_)));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn validates_rates_and_currency(_app: Application) -> laravel::Result<()> {
    let error = outlets()
        .create(NewOutlet::new("bad", "Bad", "Asia/Jakarta", "IDR").tax_rate_bps(10_001))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::InvalidRate { .. }));

    let error = outlets()
        .create(NewOutlet::new("bad", "Bad", "Asia/Jakarta", "idr"))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::InvalidCurrency { .. }));

    Ok(())
}

#[laravel::test(app = common::create)]
async fn register_keys_are_unique_per_outlet(_app: Application) -> laravel::Result<()> {
    let kemang = outlet("kemang").await;
    let senopati = outlet("senopati").await;

    register(kemang, "front").await;

    let error = outlets()
        .open_register(kemang, NewRegister::new("front", "Front"))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::DuplicateKey { .. }));

    let other = outlets()
        .open_register(senopati, NewRegister::new("front", "Front"))
        .await?;

    assert_eq!(other.outlet_id, senopati);

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivated_outlet_rejects_new_registers(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;

    let deactivated = outlets().set_outlet_active(outlet_id, false).await?;
    assert!(!deactivated.active);

    let error = outlets()
        .open_register(outlet_id, NewRegister::new("front", "Front"))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::OutletInactive(_)));

    let reactivated = outlets().set_outlet_active(outlet_id, true).await?;
    assert!(reactivated.active);

    register(outlet_id, "front").await;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivated_register_rejects_new_shifts(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;
    let register_id = register(outlet_id, "front").await;
    let staff_id = staff().await;

    let deactivated = outlets().set_register_active(register_id, false).await?;
    assert!(!deactivated.active);

    let error = outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, staff_id, 0))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::RegisterInactive(_)));

    outlets().set_register_active(register_id, true).await?;
    outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, staff_id, 0))
        .await?;

    Ok(())
}

#[laravel::test(app = common::create)]
async fn deactivated_outlet_rejects_new_shifts(_app: Application) -> laravel::Result<()> {
    let outlet_id = outlet("kemang").await;
    let register_id = register(outlet_id, "front").await;
    let staff_id = staff().await;

    outlets().set_outlet_active(outlet_id, false).await?;

    let error = outlets()
        .open_shift(OpenShift::new("shift-1", outlet_id, register_id, staff_id, 0))
        .await
        .unwrap_err();

    assert!(matches!(error, JerukError::OutletInactive(_)));

    Ok(())
}
