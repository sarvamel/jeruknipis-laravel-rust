# Usage

This page runs the daily outlet workflow: create an outlet, open a register, open a shift,
record cash, and close the shift with a reconciliation. Every example targets
`jeruknipis-laravel` `0.1.8` on `laravel-rust` 0.3.0.

The examples assume `Outlets::new()` is available as `outlets` and that the providers from
[installation.md](installation.md) are registered.

## Create an outlet

An outlet stores its key, display name, timezone, currency, default tax rate, default service
charge, and active flag. `NewOutlet::new` sets both rates to zero and the outlet to active.

```rust
use jeruknipis_laravel::{NewOutlet, Outlets};

let outlet = Outlets::new()
    .create(
        NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR")
            .tax_rate_bps(1_100)
            .service_charge_bps(500),
    )
    .await?;

assert_eq!(outlet.key, "kemang");
assert_eq!(outlet.currency, "IDR");
assert!(outlet.active);
```

Validation runs in this order ([`src/services/outlets/create.rs:14-37`](../src/services/outlets/create.rs#L14-L37)):

1. Key: trimmed, 1 to 150 bytes, no whitespace.
2. Name: trimmed, 1 to 255 bytes.
3. Timezone: trimmed, 1 to 64 bytes, no whitespace.
4. Currency: trimmed, exactly three ASCII uppercase letters.
5. Tax rate: `0..=10000`.
6. Service charge: `0..=10000`.
7. Duplicate key: an outlet with the same key already exists.

The first failing check returns its error; later checks do not run. The database also has a
global unique index on the key, but a concurrent duplicate can reach the index and surface as
`Database` instead of `DuplicateKey`.

The currency validator receives the trimmed code and exponent zero, then the package stores only
the code ([`src/support/normalize_currency.rs:5-12`](../src/support/normalize_currency.rs#L5-L12)).
The exponent is not persisted.

There is no method to change the name, timezone, currency, or rates after creation. Only
`set_outlet_active` changes a stored outlet.

## Open a register

A register belongs to exactly one outlet. Its key is unique inside that outlet; another outlet
may reuse the key.

```rust
use jeruknipis_laravel::NewRegister;

let register = outlets
    .open_register(outlet.id, NewRegister::new("front", "Front"))
    .await?;

assert_eq!(register.outlet_id, outlet.id);
assert!(register.active);
```

`open_register` first loads the outlet, then rejects an inactive outlet, then validates the key
and name, then checks the `(outlet_id, key)` pair
([`src/services/outlets/open_register.rs:13-40`](../src/services/outlets/open_register.rs#L13-L40)).
The table has a unique index on the pair, so the check is a friendly pre-check, not the only
guard.

`NewRegister::active(false)` creates an inactive register. It is stored and can be activated
later, but it cannot open a shift while inactive.

The service does not lock the outlet row while creating the register. Register creation and
outlet deactivation can interleave; the active check is a snapshot.

## Prepare a staff contact

A shift requires a Salakbali contact whose kind is `Staff`. Create one through `salakbali`:

```rust
use salakbali_laravel::{ContactKind, Contacts, NewContact};

let staff = Contacts::new()
    .create(NewContact::new(ContactKind::Staff, "Ayu"))
    .await?;

assert_eq!(staff.kind, ContactKind::Staff);
```

`open_shift` receives the raw contact ID and wraps it in `ContactId::new`
([`src/services/outlets/open_shift.rs:42-49`](../src/services/outlets/open_shift.rs#L42-L49)).
The lookup checks two things only:

- The contact exists. A missing ID returns `StaffNotFound`.
- The kind is `Staff`. A customer or supplier returns `NotStaff`.

The contact `active` flag is not checked. A deactivated staff contact can still be attached to a
new shift.

## Open a shift

A shift is one staffed period on one register. It stores a globally unique key, the outlet and
register IDs, the staff contact ID, the opening float, and the state.

```rust
use jeruknipis_laravel::OpenShift;

let shift = outlets
    .open_shift(OpenShift::new(
        "shift-1",
        outlet.id,
        register.id,
        staff.id,
        100_000,
    ))
    .await?;

assert_eq!(shift.status, ShiftStatus::Open);
assert_eq!(shift.opening_float, 100_000);
assert_eq!(shift.expected_cash, 100_000);
```

`open_shift` runs these checks inside one transaction
([`src/services/outlets/open_shift.rs:17-85`](../src/services/outlets/open_shift.rs#L17-L85)):

1. Normalize the key and validate the opening float.
2. Load the outlet.
3. Lock the register row.
4. Reject a register that belongs to another outlet.
5. Reject an inactive outlet.
6. Reject an inactive register.
7. Look up the staff contact and reject a non-staff contact.
8. Reject a duplicate shift key.
9. Reject another open shift on the same register.
10. Insert the shift with `status = Open` and `expected_cash = opening_float`.

The register lock serializes steps 9 and 10. Two callers cannot both open a shift on one
register, even without a unique index on `(register_id, status)`.

The outlet is read without a lock. A concurrent outlet deactivation can pass step 5 before the
deactivation commits.

The shift key is globally unique, not per outlet. Two outlets cannot reuse `shift-1`.

## Record cash

A movement is a signed integer and a kind. The kind is a label; the sign is the caller's
responsibility.

```rust
use jeruknipis_laravel::{CashMovementKind, NewCashMovement};

outlets
    .record_cash(
        shift.id,
        NewCashMovement::new(CashMovementKind::Sale, 50_000).reference("order:1"),
    )
    .await?;

outlets
    .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Refund, -10_000))
    .await?;

outlets
    .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Payout, -5_000))
    .await?;
```

`record_cash` locks the shift, rejects a closed shift, inserts the movement, and adds the amount
to `expected_cash` in the same transaction
([`src/services/outlets/record_cash.rs:16-43`](../src/services/outlets/record_cash.rs#L16-L43)).

The amount is validated before the transaction:

- Zero returns `InvalidAmount(0)`.
- A negative amount is accepted.
- A positive amount is accepted.

The package does not check that `Sale` is positive or that `Refund`, `Payout`, and `Drop` are
negative. A `Sale` of `-10_000` is stored as written.

The optional reference is trimmed. An empty string becomes `None`. A reference longer than 255
bytes returns `InvalidKey`, not a reference-specific error
([`src/support/normalize_reference.rs:3-22`](../src/support/normalize_reference.rs#L3-L22)).

`record_cash` has no idempotency key and the movement table has no unique business key. A retry
after an ambiguous timeout inserts a second movement and adds the amount twice. Use a consumer
guard, or reconcile the shift before retrying.

## Close a shift

Closing takes the counted cash, recomputes the expected cash, and stores the difference.

```rust
use jeruknipis_laravel::ShiftSummary;

let summary: ShiftSummary = outlets.close_shift(shift.id, 134_000).await?;

assert_eq!(summary.expected_cash, 135_000);
assert_eq!(summary.counted_cash, 134_000);
assert_eq!(summary.difference, -1_000);
assert_eq!(summary.movements.len(), 3);
assert_eq!(summary.shift.status, ShiftStatus::Closed);
```

The transaction ([`src/services/outlets/close_shift.rs:18-77`](../src/services/outlets/close_shift.rs#L18-L77)):

1. Reject a negative counted cash.
2. Lock the shift row.
3. Reject a shift that is not open.
4. Load every movement in ID order.
5. Start from the opening float and add every movement with a checked add.
6. Compute `difference = counted_cash - expected_cash`.
7. Store the closing time, expected cash, counted cash, and difference.
8. Return the shift, the three cash values, and the movement list.

The expected cash is recomputed from the movements, not read from the stored `expected_cash`
column. The two agree only if every movement was written through `record_cash`.

The function does not read `jeruknipis_cash_counts`. The closing count is the argument the caller
passes, not the sum of `CashCount` rows. If the application records denomination counts, it must
compute the total and pass it here.

After the transaction commits, `close_shift` dispatches `ShiftClosed` with the shift ID and the
outlet ID ([`src/events.rs:5-12`](../src/events.rs#L5-L12)). A listener failure returns an error
after the close is durable. A retry then returns `ShiftClosed`; treat that as already closed.

A closed shift cannot accept another movement and cannot be closed again. Both attempts return
`ShiftClosed`.

## Read methods

Reads are simple queries with no active-state check.

| Call | Returns | Order | Source |
| --- | --- | --- | --- |
| `find_outlet(outlet_id)` | `Option<Outlet>` | Primary key | `src/services/outlets/find.rs:8` |
| `registers(outlet_id)` | `Vec<Register>` | Register ID | `src/services/outlets/find.rs:13` |
| `find_register(register_id)` | `Option<Register>` | Primary key | `src/services/outlets/find.rs:22` |
| `find_shift(shift_id)` | `Option<Shift>` | Primary key | `src/services/outlets/find.rs:27` |
| `cash_movements(shift_id)` | `Vec<CashMovement>` | Movement ID | `src/services/outlets/find.rs:32` |

`registers` and `cash_movements` return an empty vector when nothing matches. The `find_*`
methods return `None`. A read does not reject an inactive outlet, register, or closed shift.

There is no `find_open_shift(register_id)` helper and no method that reads a `CashCount`. Query
the model directly if the application needs either.

## Typed IDs and consumer helpers

The integration surface lets a consumer model refer to an outlet, register, or shift without
importing package queries.

```rust
use jeruknipis_laravel::{HasOutlet, HasRegister, HasShift, OutletId, RegisterId, ShiftId};

struct Order {
    outlet_id: Option<i64>,
    register_id: Option<i64>,
    shift_id: Option<i64>,
}

impl HasOutlet for Order {
    fn outlet_id(&self) -> Option<OutletId> {
        self.outlet_id.map(OutletId::new)
    }
}

impl HasRegister for Order {
    fn register_id(&self) -> Option<RegisterId> {
        self.register_id.map(RegisterId::new)
    }
}

impl HasShift for Order {
    fn shift_id(&self) -> Option<ShiftId> {
        self.shift_id.map(ShiftId::new)
    }
}
```

| Method | Returns | Source |
| --- | --- | --- |
| `find_outlet_by_id(OutletId)` | `Option<Outlet>` | `src/services/outlets/integration.rs:9` |
| `outlet_for(&impl HasOutlet)` | `Option<Outlet>` | `src/services/outlets/integration.rs:14` |
| `find_register_by_id(RegisterId)` | `Option<Register>` | `src/services/outlets/integration.rs:22` |
| `register_for(&impl HasRegister)` | `Option<Register>` | `src/services/outlets/integration.rs:27` |
| `find_shift_by_id(ShiftId)` | `Option<Shift>` | `src/services/outlets/integration.rs:35` |
| `shift_for(&impl HasShift)` | `Option<Shift>` | `src/services/outlets/integration.rs:40` |
| `outlets_by_ids(&[OutletId])` | `Vec<Outlet>` | `src/services/outlets/integration.rs:48` |
| `registers_by_ids(&[RegisterId])` | `Vec<Register>` | `src/services/outlets/integration.rs:63` |
| `shifts_by_ids(&[ShiftId])` | `Vec<Shift>` | `src/services/outlets/integration.rs:78` |

The `*_for` methods return `None` when the consumer field is `None`; they do not query. The
batch loaders return an empty vector for an empty input and order the result by primary key.

```rust
let order = Order {
    outlet_id: Some(outlet.id),
    register_id: Some(register.id),
    shift_id: Some(shift.id),
};

assert_eq!(outlets.outlet_for(&order).await?.map(|row| row.id), Some(outlet.id));
assert_eq!(outlets.register_for(&order).await?.map(|row| row.id), Some(register.id));
assert_eq!(outlets.shift_for(&order).await?.map(|row| row.id), Some(shift.id));
```

The typed IDs are newtypes over `i64` with `new`, `get`, `From<i64>`, and `Into<i64>`
([`src/integration.rs:18-100`](../src/integration.rs#L18-L100)).

## Adding a consumer column

The column helpers add a nullable `bigint` and an index. They add no foreign key, because the
package does not own the consumer table.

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

Source: [`src/integration.rs:120-136`](../src/integration.rs#L120-L136). The constants
`OUTLET_COLUMN`, `REGISTER_COLUMN`, and `SHIFT_COLUMN` hold the column names if the application
adds the column by hand.

## A complete day

The following sequence creates one outlet, one register, one staff contact, and one shift, then
records a sale, a refund, and a payout, and closes with a one thousand unit shortage.

```rust
use jeruknipis_laravel::{
    CashMovementKind, NewCashMovement, NewOutlet, NewRegister, OpenShift, Outlets, ShiftStatus,
};
use salakbali_laravel::{ContactKind, Contacts, NewContact};

async fn day() -> laravel::Result<()> {
    let outlets = Outlets::new();

    let outlet = outlets
        .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR").tax_rate_bps(1_100))
        .await?;

    let register = outlets
        .open_register(outlet.id, NewRegister::new("front", "Front"))
        .await?;

    let staff = Contacts::new()
        .create(NewContact::new(ContactKind::Staff, "Ayu"))
        .await?;

    let shift = outlets
        .open_shift(OpenShift::new(
            "kemang:2026-12-14:front",
            outlet.id,
            register.id,
            staff.id,
            100_000,
        ))
        .await?;

    outlets
        .record_cash(
            shift.id,
            NewCashMovement::new(CashMovementKind::Sale, 50_000).reference("order:1"),
        )
        .await?;
    outlets
        .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Refund, -10_000))
        .await?;
    outlets
        .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Payout, -5_000))
        .await?;

    let summary = outlets.close_shift(shift.id, 134_000).await?;

    assert_eq!(summary.expected_cash, 135_000);
    assert_eq!(summary.counted_cash, 134_000);
    assert_eq!(summary.difference, -1_000);
    assert_eq!(summary.shift.status, ShiftStatus::Closed);

    let stored = outlets.find_shift(shift.id).await?.expect("shift");
    assert_eq!(stored.difference, Some(-1_000));

    Ok(())
}
```

The same numbers appear in the tests:
[`tests/outlets.rs:71-109`](../tests/outlets.rs#L71-L109) for an exact count and
[`tests/outlets.rs:112-127`](../tests/outlets.rs#L112-L127) for a shortage.

## Sources

- `src/services/outlets/create.rs:14-37`
- `src/services/outlets/open_register.rs:13-40`
- `src/services/outlets/open_shift.rs:17-85`
- `src/services/outlets/record_cash.rs:16-43`
- `src/services/outlets/close_shift.rs:18-77`
- `src/services/outlets/find.rs:8-38`
- `src/services/outlets/integration.rs:9-90`
- `src/models/shift.rs:5-58`, `src/models/cash_movement.rs:9-50`
- `src/support/normalize_key.rs:3-13`, `src/support/normalize_name.rs:3-13`,
  `src/support/normalize_timezone.rs:3-15`, `src/support/normalize_currency.rs:5-12`,
  `src/support/normalize_reference.rs:3-22`, `src/support/rate.rs:3-9`,
  `src/support/amount.rs:3-9`, `src/support/cash.rs:3-9`
- `tests/outlets.rs:39-294`, `tests/integration.rs:35-90`
