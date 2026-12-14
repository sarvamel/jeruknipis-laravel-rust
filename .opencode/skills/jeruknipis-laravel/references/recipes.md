# Recipes

Task recipes for `jeruknipis-laravel` `0.1.1`. Each recipe is a complete call sequence, not a
fragment. The package is used through `Outlets::new()`.

## Create an outlet with rates

```rust
use jeruknipis_laravel::{NewOutlet, Outlets};

let outlet = Outlets::new()
    .create(
        NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR")
            .tax_rate_bps(1_100)
            .service_charge_bps(500),
    )
    .await?;

assert_eq!(outlet.tax_rate_bps, 1_100);
assert_eq!(outlet.service_charge_bps, 500);
```

Rates are basis points: 1,100 is 11 percent, 500 is 5 percent. Each rate must be in
`0..=10000`. The two rates are checked separately.

## Create an inactive outlet

```rust
let outlet = Outlets::new()
    .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR").active(false))
    .await?;

assert!(!outlet.active);
```

An inactive outlet cannot receive a register or a shift until it is activated.

## Activate or deactivate an outlet

```rust
let outlet = Outlets::new().set_outlet_active(outlet.id, false).await?;
assert!(!outlet.active);

let outlet = Outlets::new().set_outlet_active(outlet.id, true).await?;
assert!(outlet.active);
```

The call returns the stored row. It does not delete history.

## Open a register

```rust
use jeruknipis_laravel::NewRegister;

let register = Outlets::new()
    .open_register(outlet.id, NewRegister::new("front", "Front"))
    .await?;

assert_eq!(register.outlet_id, outlet.id);
assert!(register.active);
```

The key is unique inside the outlet. Another outlet can reuse `front`.

## Create an inactive register

```rust
let register = Outlets::new()
    .open_register(outlet.id, NewRegister::new("front", "Front").active(false))
    .await?;

assert!(!register.active);
```

The register is stored, but it cannot open a shift until it is activated.

## Prepare a staff contact

```rust
use salakbali_laravel::{ContactKind, Contacts, NewContact};

let staff = Contacts::new()
    .create(NewContact::new(ContactKind::Staff, "Ayu"))
    .await?;

assert_eq!(staff.kind, ContactKind::Staff);
```

Only the kind is checked by `open_shift`. The contact `active` flag is not.

## Open a shift

```rust
use jeruknipis_laravel::OpenShift;

let shift = Outlets::new()
    .open_shift(OpenShift::new(
        "kemang:2026-12-14:front",
        outlet.id,
        register.id,
        staff.id,
        100_000,
    ))
    .await?;

assert_eq!(shift.status, jeruknipis_laravel::ShiftStatus::Open);
assert_eq!(shift.opening_float, 100_000);
assert_eq!(shift.expected_cash, 100_000);
```

The shift key is globally unique. The opening float is zero or positive.

## Record a sale

```rust
use jeruknipis_laravel::{CashMovementKind, NewCashMovement};

Outlets::new()
    .record_cash(
        shift.id,
        NewCashMovement::new(CashMovementKind::Sale, 50_000).reference("order:1"),
    )
    .await?;
```

The amount is positive. The reference is optional and trimmed.

## Record a refund

```rust
Outlets::new()
    .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Refund, -10_000))
    .await?;
```

A refund is stored as a negative amount. The package does not enforce the sign; the caller
does.

## Record a payout or a drop

```rust
Outlets::new()
    .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Payout, -5_000))
    .await?;

Outlets::new()
    .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Drop, -20_000))
    .await?;
```

Both reduce the expected cash.

## Record a float adjustment

```rust
Outlets::new()
    .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Float, 5_000))
    .await?;
```

`Float` is only a label. `open_shift` does not create a `Float` movement for the opening float;
the float is stored on the shift row.

## Close with an exact count

The expected cash is the opening float plus every movement. With a `100_000` float and the three
movements from the sale, refund, and payout recipes (a net `+35_000`), the expected cash is
`135_000`.

```rust
let summary = Outlets::new().close_shift(shift.id, 135_000).await?;

assert_eq!(summary.expected_cash, 135_000);
assert_eq!(summary.counted_cash, 135_000);
assert_eq!(summary.difference, 0);
assert_eq!(summary.shift.status, jeruknipis_laravel::ShiftStatus::Closed);
```

## Close with an overage

```rust
let summary = Outlets::new().close_shift(shift.id, 136_000).await?;

assert_eq!(summary.difference, 1_000);
```

## Close with a shortage

```rust
let summary = Outlets::new().close_shift(shift.id, 134_000).await?;

assert_eq!(summary.difference, -1_000);
```

## Recover from a duplicate open-shift call

`open_shift` returns `ShiftAlreadyOpen` when the register already has an open shift. There is no
`find_open_shift` helper; query the model directly.

```rust
use jeruknipis_laravel::{Shift, ShiftStatus};

let open = Shift::query()
    .filter(Shift::register_id.eq(register.id))
    .filter(Shift::status.eq(ShiftStatus::Open))
    .first()
    .await?;

assert!(open.is_some());
```

Source for the guard: [`src/services/outlets/open_shift.rs:55-62`](../../../../src/services/outlets/open_shift.rs#L55-L62).

## Treat a close retry as success

```rust
use jeruknipis_laravel::JerukError;

match Outlets::new().close_shift(shift.id, 135_000).await {
    Ok(summary) => summary,
    Err(JerukError::ShiftClosed(id)) => {
        let stored = Outlets::new().find_shift(id).await?.expect("shift");
        assert_eq!(stored.status, jeruknipis_laravel::ShiftStatus::Closed);
        // The close is durable; do not close again.
        return Ok(());
    }
    Err(error) => return Err(error),
}
```

The close transaction commits before the event is dispatched. A listener failure returns an
error after the commit.

## Read a shift and its movements

```rust
let stored = Outlets::new().find_shift(shift.id).await?.expect("shift");
let movements = Outlets::new().cash_movements(shift.id).await?;

assert_eq!(stored.status, jeruknipis_laravel::ShiftStatus::Closed);
assert_eq!(movements.len(), 4);
```

`cash_movements` orders by movement ID.

## Load several outlets by typed ID

```rust
use jeruknipis_laravel::OutletId;

let ids = [OutletId::new(first.id), OutletId::new(second.id)];
let rows = Outlets::new().outlets_by_ids(&ids).await?;

assert_eq!(rows.len(), 2);
```

An empty slice returns an empty vector without a query.

## Refer to an outlet from a consumer table

```rust
use jeruknipis_laravel::{HasOutlet, OutletId};

struct Order {
    outlet_id: Option<i64>,
}

impl HasOutlet for Order {
    fn outlet_id(&self) -> Option<OutletId> {
        self.outlet_id.map(OutletId::new)
    }
}

let order = Order { outlet_id: Some(outlet.id) };
let resolved = Outlets::new().outlet_for(&order).await?;

assert_eq!(resolved.map(|row| row.id), Some(outlet.id));
```

`outlet_for` returns `None` without a query when the field is `None`.

## Add a consumer column

```rust
pub async fn migrate(tx: &mut laravel::db::Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            jeruknipis_laravel::outlet_column(table);
            jeruknipis_laravel::register_column(table);
            jeruknipis_laravel::shift_column(table);
            table.timestamps();
        })
        .await
}
```

The helper adds a nullable `bigint` and a non-unique index. Add the reference column before the
table has production data, or provide a backfill.

## Render a status

```rust
use jeruknipis_laravel::ShiftStatus;

let label = match shift.status {
    ShiftStatus::Open => "open",
    ShiftStatus::Closed => "closed",
};

assert_eq!(shift.status.as_str(), label);
```

## Write a cash count directly

The package does not write `CashCount` rows. If the consumer wants them, it writes the model and
still passes the total to `close_shift`.

```rust
use jeruknipis_laravel::{CashCount, CashCountKind};
use laravel::model::create;

create!(CashCount {
    shift_id: shift.id,
    kind: CashCountKind::Closing,
    denomination: 1_000,
    count: 135,
    ..
})
.await?;
```

The count rows do not affect `close_shift`. The caller computes `135 * 1_000` and passes the
total.

## Sources

- `src/services/outlets/create.rs:14-37`
- `src/services/outlets/open_register.rs:13-40`
- `src/services/outlets/open_shift.rs:17-85`
- `src/services/outlets/record_cash.rs:16-43`
- `src/services/outlets/close_shift.rs:18-77`
- `src/services/outlets/set_outlet_active.rs:12-18`
- `src/services/outlets/set_register_active.rs:12-22`
- `src/services/outlets/find.rs:8-38`
- `src/services/outlets/integration.rs:7-91`
- `src/support/types/new_outlet.rs:3-56`, `src/support/types/new_register.rs:3-27`,
  `src/support/types/open_shift.rs:3-33`, `src/support/types/new_cash_movement.rs:5-29`
- `tests/outlets.rs:39-294`, `tests/integration.rs:35-90`
