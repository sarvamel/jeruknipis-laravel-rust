# API

Exact public surface for `jeruknipis-laravel` `0.1.1` at commit `2d1453c`. Every item here is
re-exported from the crate root by [`src/lib.rs:27-36`](../../../../src/lib.rs#L27-L36).

## Models

### `Outlet`

A place that sells. Table `jeruknipis_outlets`.

[`src/models/outlet.rs:6-28`](../../../../src/models/outlet.rs#L6-L28)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `key` | `String` | Stable key, unique across outlets |
| `name` | `String` | Display name |
| `timezone` | `String` | IANA name, trimmed and length-checked only |
| `currency` | `String` | Three-letter code |
| `tax_rate_bps` | `i64` | Default tax rate in basis points |
| `service_charge_bps` | `i64` | Default service charge in basis points |
| `active` | `bool` | Whether new registers and shifts are allowed |
| `created_at` | `Timestamp` | |
| `updated_at` | `Timestamp` | |

### `Register`

A cash drawer inside one outlet. Table `jeruknipis_registers`.

[`src/models/register.rs:6-22`](../../../../src/models/register.rs#L6-L22)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `outlet_id` | `i64` | Owning outlet |
| `key` | `String` | Unique within the outlet |
| `name` | `String` | Display name |
| `active` | `bool` | Whether new shifts are allowed |
| `created_at` | `Timestamp` | |
| `updated_at` | `Timestamp` | |

### `Shift`

One staffed period on one register. Table `jeruknipis_shifts`.

[`src/models/shift.rs:28-58`](../../../../src/models/shift.rs#L28-L58)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `key` | `String` | Stable key, unique across shifts |
| `outlet_id` | `i64` | Owning outlet |
| `register_id` | `i64` | Register the shift runs on |
| `staff_contact_id` | `i64` | Salakbali contact, no foreign key |
| `status` | `ShiftStatus` | `Open` or `Closed` |
| `opened_at` | `Timestamp` | |
| `closed_at` | `Option<Timestamp>` | |
| `opening_float` | `i64` | Cash at opening |
| `expected_cash` | `i64` | Float plus movements |
| `counted_cash` | `Option<i64>` | Cash counted at closing |
| `difference` | `Option<i64>` | Counted minus expected |
| `created_at` | `Timestamp` | |
| `updated_at` | `Timestamp` | |

### `ShiftStatus`

[`src/models/shift.rs:9-24`](../../../../src/models/shift.rs#L9-L24)

| Variant | Stored name | Meaning |
| --- | --- | --- |
| `Open` | `open` | Accepts cash movements |
| `Closed` | `closed` | Reconciled and read-only |

`as_str()` returns the stored name.

### `CashCount`

One denomination count during a shift. Table `jeruknipis_cash_counts`.

[`src/models/cash_count.rs:31-44`](../../../../src/models/cash_count.rs#L31-L44)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `shift_id` | `i64` | Owning shift |
| `kind` | `CashCountKind` | `Opening`, `Closing`, or `Spot` |
| `denomination` | `i64` | Denomination in minor units |
| `count` | `i64` | Number of notes or coins |
| `created_at` | `Timestamp` | |

`CashCountKind` is at [`src/models/cash_count.rs:9-27`](../../../../src/models/cash_count.rs#L9-L27).
The model and table exist, but no service method writes or reads a row.

### `CashMovement`

One signed cash change on a shift. Table `jeruknipis_cash_movements`.

[`src/models/cash_movement.rs:37-50`](../../../../src/models/cash_movement.rs#L37-L50)

| Field | Type | Meaning |
| --- | --- | --- |
| `id` | `i64` | Primary key |
| `shift_id` | `i64` | Owning shift |
| `kind` | `CashMovementKind` | Label |
| `amount` | `i64` | Signed, non-zero |
| `reference` | `Option<String>` | External reference |
| `created_at` | `Timestamp` | |

`CashMovementKind` is at [`src/models/cash_movement.rs:9-33`](../../../../src/models/cash_movement.rs#L9-L33).

| Variant | Stored name | Typical sign |
| --- | --- | --- |
| `Sale` | `sale` | Positive |
| `Refund` | `refund` | Negative |
| `Payout` | `payout` | Negative |
| `Drop` | `drop` | Negative |
| `Float` | `float` | Any |

The sign is a convention, not a rule. `record_cash` accepts any non-zero amount for any kind.

## Input types

### `NewOutlet`

[`src/support/types/new_outlet.rs:3-56`](../../../../src/support/types/new_outlet.rs#L3-L56)

| Field | Type | Default from `new` |
| --- | --- | --- |
| `key` | `String` | Required |
| `name` | `String` | Required |
| `timezone` | `String` | Required |
| `currency` | `String` | Required |
| `tax_rate_bps` | `i64` | `0` |
| `service_charge_bps` | `i64` | `0` |
| `active` | `bool` | `true` |

Builders: `new(key, name, timezone, currency)`, `tax_rate_bps(i64)`,
`service_charge_bps(i64)`, `active(bool)`.

### `NewRegister`

[`src/support/types/new_register.rs:3-27`](../../../../src/support/types/new_register.rs#L3-L27)

| Field | Type | Default from `new` |
| --- | --- | --- |
| `key` | `String` | Required |
| `name` | `String` | Required |
| `active` | `bool` | `true` |

Builders: `new(key, name)`, `active(bool)`.

### `OpenShift`

[`src/support/types/open_shift.rs:3-33`](../../../../src/support/types/open_shift.rs#L3-L33)

| Field | Type | Meaning |
| --- | --- | --- |
| `key` | `String` | Globally unique shift key |
| `outlet_id` | `i64` | Owning outlet |
| `register_id` | `i64` | Register |
| `staff_contact_id` | `i64` | Salakbali staff contact |
| `opening_float` | `i64` | Zero or positive |

Builder: `new(key, outlet_id, register_id, staff_contact_id, opening_float)`.

### `NewCashMovement`

[`src/support/types/new_cash_movement.rs:5-29`](../../../../src/support/types/new_cash_movement.rs#L5-L29)

| Field | Type | Meaning |
| --- | --- | --- |
| `kind` | `CashMovementKind` | Label |
| `amount` | `i64` | Non-zero signed amount |
| `reference` | `Option<String>` | Optional external reference |

Builder: `new(kind, amount)` and `reference(impl Into<String>)`.

### `ShiftSummary`

[`src/support/types/shift_summary.rs:5-16`](../../../../src/support/types/shift_summary.rs#L5-L16)

| Field | Type | Meaning |
| --- | --- | --- |
| `shift` | `Shift` | Closed shift |
| `expected_cash` | `i64` | Recomputed float plus movements |
| `counted_cash` | `i64` | The argument passed to `close_shift` |
| `difference` | `i64` | Counted minus expected |
| `movements` | `Vec<CashMovement>` | Movements in ID order |

## Service

`Outlets` is zero-sized and `Copy`. Every method takes `&self`.

[`src/services/outlets/mod.rs:16-25`](../../../../src/services/outlets/mod.rs#L16-L25)

```rust
pub struct Outlets;

impl Outlets {
    pub fn new() -> Self;
}
```

## Methods

| Method | Signature | Source |
| --- | --- | --- |
| `create` | `async fn create(&self, input: NewOutlet) -> JerukResult<Outlet>` | `src/services/outlets/create.rs:14` |
| `open_register` | `async fn open_register(&self, outlet_id: i64, input: NewRegister) -> JerukResult<Register>` | `src/services/outlets/open_register.rs:13` |
| `open_shift` | `async fn open_shift(&self, input: OpenShift) -> JerukResult<Shift>` | `src/services/outlets/open_shift.rs:17` |
| `record_cash` | `async fn record_cash(&self, shift_id: i64, input: NewCashMovement) -> JerukResult<()>` | `src/services/outlets/record_cash.rs:16` |
| `close_shift` | `async fn close_shift(&self, shift_id: i64, counted_cash: i64) -> JerukResult<ShiftSummary>` | `src/services/outlets/close_shift.rs:18` |
| `set_outlet_active` | `async fn set_outlet_active(&self, outlet_id: i64, active: bool) -> JerukResult<Outlet>` | `src/services/outlets/set_outlet_active.rs:12` |
| `set_register_active` | `async fn set_register_active(&self, register_id: i64, active: bool) -> JerukResult<Register>` | `src/services/outlets/set_register_active.rs:12` |
| `find_outlet` | `async fn find_outlet(&self, outlet_id: i64) -> JerukResult<Option<Outlet>>` | `src/services/outlets/find.rs:8` |
| `registers` | `async fn registers(&self, outlet_id: i64) -> JerukResult<Vec<Register>>` | `src/services/outlets/find.rs:13` |
| `find_register` | `async fn find_register(&self, register_id: i64) -> JerukResult<Option<Register>>` | `src/services/outlets/find.rs:22` |
| `find_shift` | `async fn find_shift(&self, shift_id: i64) -> JerukResult<Option<Shift>>` | `src/services/outlets/find.rs:27` |
| `cash_movements` | `async fn cash_movements(&self, shift_id: i64) -> JerukResult<Vec<CashMovement>>` | `src/services/outlets/find.rs:32` |

### Behavior per method

- `create`: validates key, name, timezone, currency, both rates, then checks the key.
- `open_register`: loads the outlet, rejects inactive, validates key and name, checks the
  `(outlet_id, key)` pair.
- `open_shift`: transaction; locks the register; checks outlet ownership, outlet active,
  register active, staff contact, key, and one open shift; inserts.
- `record_cash`: validates amount and reference; transaction; locks the shift; rejects closed;
  inserts the movement; increments `expected_cash`.
- `close_shift`: validates counted cash; transaction; locks the shift; rejects closed; recomputes
  expected cash; stores counted and difference; dispatches `ShiftClosed`.
- `set_outlet_active`, `set_register_active`: load, update the flag, return the row.
- Reads: plain queries; no active check.

## Integration surface

### Typed IDs

[`src/integration.rs:18-100`](../../../../src/integration.rs#L18-L100)

| Type | Constructor | Accessor | Conversions |
| --- | --- | --- | --- |
| `OutletId` | `OutletId::new(i64)` | `get() -> i64` | `From<i64>`, `From<OutletId> for i64` |
| `RegisterId` | `RegisterId::new(i64)` | `get() -> i64` | `From<i64>`, `From<RegisterId> for i64` |
| `ShiftId` | `ShiftId::new(i64)` | `get() -> i64` | `From<i64>`, `From<ShiftId> for i64` |

All three derive `Clone`, `Copy`, `Debug`, `PartialEq`, `Eq`, `Hash`, `PartialOrd`, and `Ord`.

### Traits

[`src/integration.rs:102-118`](../../../../src/integration.rs#L102-L118)

```rust
pub trait HasOutlet {
    fn outlet_id(&self) -> Option<OutletId>;
}

pub trait HasRegister {
    fn register_id(&self) -> Option<RegisterId>;
}

pub trait HasShift {
    fn shift_id(&self) -> Option<ShiftId>;
}
```

A consumer model implements the traits for the columns it stores. The `Option` lets a row exist
before the reference is set.

### Integration methods

[`src/services/outlets/integration.rs:7-91`](../../../../src/services/outlets/integration.rs#L7-L91)

| Method | Returns |
| --- | --- |
| `find_outlet_by_id(OutletId)` | `Option<Outlet>` |
| `outlet_for(&impl HasOutlet)` | `Option<Outlet>` |
| `find_register_by_id(RegisterId)` | `Option<Register>` |
| `register_for(&impl HasRegister)` | `Option<Register>` |
| `find_shift_by_id(ShiftId)` | `Option<Shift>` |
| `shift_for(&impl HasShift)` | `Option<Shift>` |
| `outlets_by_ids(&[OutletId])` | `Vec<Outlet>` in ID order |
| `registers_by_ids(&[RegisterId])` | `Vec<Register>` in ID order |
| `shifts_by_ids(&[ShiftId])` | `Vec<Shift>` in ID order |

The `*_for` methods return `None` when the consumer field is `None` and do not query. The batch
loaders return an empty vector for an empty slice.

### Column helpers and constants

[`src/integration.rs:5-16`](../../../../src/integration.rs#L5-L16) and
[`src/integration.rs:120-136`](../../../../src/integration.rs#L120-L136)

| Item | Value or effect |
| --- | --- |
| `OUTLET_TABLE` | `jeruknipis_outlets` |
| `OUTLET_COLUMN` | `outlet_id` |
| `REGISTER_TABLE` | `jeruknipis_registers` |
| `REGISTER_COLUMN` | `register_id` |
| `SHIFT_TABLE` | `jeruknipis_shifts` |
| `SHIFT_COLUMN` | `shift_id` |
| `outlet_column(&mut Blueprint)` | Nullable `bigint` plus an index |
| `register_column(&mut Blueprint)` | Nullable `bigint` plus an index |
| `shift_column(&mut Blueprint)` | Nullable `bigint` plus an index |

The helpers add no foreign key.

## Event

[`src/events.rs:5-12`](../../../../src/events.rs#L5-L12)

```rust
pub struct ShiftClosed {
    pub shift_id: i64,
    pub outlet_id: i64,
}
```

Dispatched after the close transaction commits. It is the only package event.

## Errors

`JerukError` has 18 variants. The full table is in
[errors-and-pitfalls.md](errors-and-pitfalls.md#error-contract).

[`src/error.rs:6-88`](../../../../src/error.rs#L6-L88)

## Provider

[`src/provider.rs:4-14`](../../../../src/provider.rs#L4-L14)

```rust
pub struct JeruknipisServiceProvider;

impl ServiceProvider for JeruknipisServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(package_migrations());
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}
```

Register `SalakbaliServiceProvider` first.

## Example

```rust,no_run
use jeruknipis_laravel::{
    CashMovementKind, NewCashMovement, NewOutlet, NewRegister, OpenShift, Outlets,
};
use salakbali_laravel::{ContactKind, Contacts, NewContact};

async fn example() -> laravel::Result<()> {
    let outlets = Outlets::new();

    let outlet = outlets
        .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR"))
        .await?;
    let register = outlets
        .open_register(outlet.id, NewRegister::new("front", "Front"))
        .await?;
    let staff = Contacts::new()
        .create(NewContact::new(ContactKind::Staff, "Ayu"))
        .await?;
    let shift = outlets
        .open_shift(OpenShift::new("shift-1", outlet.id, register.id, staff.id, 100_000))
        .await?;

    outlets
        .record_cash(
            shift.id,
            NewCashMovement::new(CashMovementKind::Sale, 25_000).reference("order:1"),
        )
        .await?;

    let summary = outlets.close_shift(shift.id, 125_000).await?;
    assert_eq!(summary.difference, 0);

    Ok(())
}
```

## Sources

- `src/lib.rs:27-36`
- `src/models/outlet.rs:6-28`, `src/models/register.rs:6-22`,
  `src/models/shift.rs:9-58`, `src/models/cash_count.rs:9-44`,
  `src/models/cash_movement.rs:9-50`
- `src/support/types/new_outlet.rs:3-56`, `src/support/types/new_register.rs:3-27`,
  `src/support/types/open_shift.rs:3-33`, `src/support/types/new_cash_movement.rs:5-29`,
  `src/support/types/shift_summary.rs:5-16`
- `src/services/outlets/mod.rs:16-51`
- `src/services/outlets/create.rs:14-37`, `src/services/outlets/open_register.rs:13-40`,
  `src/services/outlets/open_shift.rs:17-85`, `src/services/outlets/record_cash.rs:16-43`,
  `src/services/outlets/close_shift.rs:18-77`,
  `src/services/outlets/set_outlet_active.rs:12-18`,
  `src/services/outlets/set_register_active.rs:12-22`, `src/services/outlets/find.rs:8-38`,
  `src/services/outlets/integration.rs:7-91`
- `src/integration.rs:1-136`, `src/events.rs:1-12`, `src/error.rs:1-103`,
  `src/provider.rs:1-15`
