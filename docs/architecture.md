# Architecture

This page describes the package internals: the crate map, the schema, the write paths, the
concurrency guards, the event boundary, and the dependency direction. It targets
`jeruknipis-laravel` `0.1.1` at commit `2d1453c`.

## Crate map

```text
src/
├── lib.rs                  public exports and the crate doc test
├── provider.rs             JeruknipisServiceProvider
├── error.rs                JerukError, JerukResult, unpack
├── events.rs               ShiftClosed
├── integration.rs          typed IDs, consumer traits, column helpers
├── models/
│   ├── outlet.rs           Outlet
│   ├── register.rs         Register
│   ├── shift.rs            Shift, ShiftStatus
│   ├── cash_count.rs       CashCount, CashCountKind
│   └── cash_movement.rs    CashMovement, CashMovementKind
├── services/outlets/
│   ├── mod.rs              Outlets, outlet, lock_register, lock_shift
│   ├── create.rs           create
│   ├── open_register.rs    open_register
│   ├── open_shift.rs       open_shift
│   ├── record_cash.rs      record_cash
│   ├── close_shift.rs      close_shift
│   ├── set_outlet_active.rs
│   ├── set_register_active.rs
│   ├── find.rs             five read methods
│   └── integration.rs      nine typed and batch methods
└── support/
    ├── amount.rs           non-zero movement amount
    ├── cash.rs             non-negative cash
    ├── rate.rs             basis points 0..=10000
    ├── normalize_currency.rs
    ├── normalize_key.rs
    ├── normalize_name.rs
    ├── normalize_reference.rs
    ├── normalize_timezone.rs
    └── types/              NewOutlet, NewRegister, OpenShift,
                            NewCashMovement, ShiftSummary
```

The public surface is re-exported from [`src/lib.rs:27-36`](../src/lib.rs#L27-L36). The module
tree is private; consumers import from the crate root.

## Schema

The migration is
[`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L1-L92).

### `jeruknipis_outlets`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | bigint primary key | |
| `key` | varchar(191) | Unique across all outlets |
| `name` | varchar(255) | Display name |
| `timezone` | varchar(255) | Application limit is 64 bytes |
| `currency` | varchar(3) | Three ASCII uppercase letters |
| `tax_rate_bps` | bigint, default 0 | Basis points |
| `service_charge_bps` | bigint, default 0 | Basis points |
| `active` | boolean, default true | |
| `created_at`, `updated_at` | timestamps | |

Source: [`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:5-17`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L5-L17).

### `jeruknipis_registers`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | bigint primary key | |
| `outlet_id` | bigint | Foreign key to outlets, cascade on delete |
| `key` | varchar(191) | Unique with `outlet_id` |
| `name` | varchar(255) | |
| `active` | boolean, default true | |
| `created_at`, `updated_at` | timestamps | |

Unique index: `(outlet_id, key)`
([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:19-33`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L19-L33)).

### `jeruknipis_shifts`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | bigint primary key | |
| `key` | varchar(191) | Unique across all shifts |
| `outlet_id` | bigint | Foreign key, cascade on delete |
| `register_id` | bigint | Foreign key, cascade on delete |
| `staff_contact_id` | bigint | No foreign key to Salakbali |
| `status` | varchar(255) | `open` or `closed` |
| `opened_at` | timestamp | |
| `closed_at` | timestamp, nullable | |
| `opening_float` | bigint, default 0 | |
| `expected_cash` | bigint, default 0 | |
| `counted_cash` | bigint, nullable | |
| `difference` | bigint, nullable | |
| `created_at`, `updated_at` | timestamps | |

Index: `(register_id, status)`, not unique
([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:35-59`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L35-L59)).
The one-open-shift rule is enforced by the register row lock, not by a unique index.

`staff_contact_id` has no foreign key. A contact deleted in Salakbali leaves the shift intact,
and the shift keeps the stored ID.

### `jeruknipis_cash_counts`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | bigint primary key | |
| `shift_id` | bigint | Foreign key, cascade on delete |
| `kind` | varchar(255) | `opening`, `closing`, or `spot` |
| `denomination` | bigint | Minor units |
| `count` | bigint | Number of notes or coins |
| `created_at` | timestamp | No `updated_at` |

Index: `(shift_id, kind)`
([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:61-75`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L61-L75)).
The table and model are exported, but no service method writes or reads them.

### `jeruknipis_cash_movements`

| Column | Type | Notes |
| --- | --- | --- |
| `id` | bigint primary key | |
| `shift_id` | bigint | Foreign key, cascade on delete |
| `kind` | varchar(255) | `sale`, `refund`, `payout`, `drop`, or `float` |
| `amount` | bigint | Signed, non-zero |
| `reference` | varchar(255), nullable | |
| `created_at` | timestamp | No `updated_at` |

Index: `shift_id`
([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:77-91`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L77-L91)).

## Write paths

### Create an outlet

1. Normalize key, name, timezone, and currency.
2. Validate both rates.
3. Check the key with a `SELECT EXISTS`.
4. Insert the row.

Source: [`src/services/outlets/create.rs:14-37`](../src/services/outlets/create.rs#L14-L37).

### Open a register

1. Load the outlet; a missing row is `OutletNotFound`.
2. Reject an inactive outlet.
3. Normalize key and name.
4. Check the `(outlet_id, key)` pair.
5. Insert the register.

Source: [`src/services/outlets/open_register.rs:13-40`](../src/services/outlets/open_register.rs#L13-L40).

### Open a shift

One transaction:

1. Normalize the key and validate the float.
2. Load the outlet.
3. Lock the register row with `lock_for_update`.
4. Check that the register belongs to the outlet.
5. Check that the outlet and register are active.
6. Load the staff contact through Salakbali and check its kind.
7. Check the shift key.
8. Check for another open shift on the register.
9. Insert the shift.

Source: [`src/services/outlets/open_shift.rs:17-85`](../src/services/outlets/open_shift.rs#L17-L85).

### Record cash

One transaction:

1. Validate the amount and normalize the reference.
2. Lock the shift row.
3. Reject a shift that is not open.
4. Insert the movement.
5. Apply `expected_cash += amount` with an SQL increment.

Source: [`src/services/outlets/record_cash.rs:16-43`](../src/services/outlets/record_cash.rs#L16-L43).

The increment is part of the update statement, so it does not read the old value into Rust.
The shift row lock serializes two concurrent movements on the same shift.

### Close a shift

One transaction:

1. Reject a negative counted cash.
2. Lock the shift row.
3. Reject a shift that is not open.
4. Load every movement ordered by ID.
5. Sum the opening float and every movement with checked arithmetic.
6. Compute the difference with a checked subtraction.
7. Store the closing time, expected cash, counted cash, and difference.

Source: [`src/services/outlets/close_shift.rs:18-77`](../src/services/outlets/close_shift.rs#L18-L77).

The sum uses the movement rows, not the stored `expected_cash` column. A movement inserted
outside `record_cash` changes the closing result but not the stored column until the close
overwrites it.

### Activate and deactivate

`set_outlet_active` loads the outlet, updates the flag, and returns the row
([`src/services/outlets/set_outlet_active.rs:12-18`](../src/services/outlets/set_outlet_active.rs#L12-L18)).
`set_register_active` does the same for a register
([`src/services/outlets/set_register_active.rs:12-22`](../src/services/outlets/set_register_active.rs#L12-L22)).
Neither method locks the row. Two concurrent calls can interleave; the last write wins.

## Concurrency

| Operation | Guard | Effect |
| --- | --- | --- |
| Create outlet | Global unique index on `key` | A race surfaces as `Database` |
| Open register | Unique index on `(outlet_id, key)` | A race surfaces as `Database` |
| Open shift | Register row lock | One open shift per register |
| Open shift | Global unique index on `key` | A race surfaces as `Database` |
| Record cash | Shift row lock | Serialized movements on one shift |
| Close shift | Shift row lock | One close, no movement after close |
| Set active | None | Last write wins |
| Reads | None | Snapshot only |

The lock order in `open_shift` is register first, then the outlet read. No path locks the
outlet and then the register, so the two operations cannot form a lock cycle.

The one-open-shift rule is a read followed by an insert under the register lock. The lock is
what makes it safe; the `(register_id, status)` index only speeds the read.

## Event

`ShiftClosed` is the only event
([`src/events.rs:5-12`](../src/events.rs#L5-L12)):

```rust
pub struct ShiftClosed {
    pub shift_id: i64,
    pub outlet_id: i64,
}
```

It is dispatched after the transaction commits
([`src/services/outlets/close_shift.rs:67-76`](../src/services/outlets/close_shift.rs#L67-L76)).
A listener that returns an error makes `close_shift` return that error after the shift is
already closed. A retry returns `JerukError::ShiftClosed`.

There are no events for outlet creation, register creation, shift opening, or cash movements.

## Error boundary

Every service method returns `JerukResult<T>`, which is `Result<T, JerukError>`
([`src/error.rs:1-2`](../src/error.rs#L1-L2)). The transaction closures return
`laravel::Result<T>` and are converted by `unpack`
([`src/error.rs:96-102`](../src/error.rs#L96-L102)):

```rust
pub(crate) fn unpack<T>(outcome: laravel::Result<T>) -> JerukResult<T> {
    outcome.map_err(|error| {
        if let Some(error) = error.downcast_ref::<JerukError>() {
            return error.clone();
        }
        JerukError::Database(error)
    })
}
```

A `JerukError` raised inside a transaction survives the framework wrapper and is cloned back.
Any other error becomes `JerukError::Database`. That includes a `SalakError` from the contact
lookup: `salakbali` errors convert into `laravel::Error` through the framework's blanket
conversion, then fail the downcast.

`InvalidCurrency` is the exception. `normalize_currency` maps the `DukuError` into a
`JerukError::InvalidCurrency` with the original message before the transaction starts
([`src/support/normalize_currency.rs:5-12`](../src/support/normalize_currency.rs#L5-L12)).

## Dependency direction

```text
consumer application
  └── jeruknipis-laravel
        ├── laravel-rust 0.3.0
        ├── salakbali-laravel 0.1.0
        ├── dukupalembang-laravel 0.1.0
        ├── serde 1
        └── thiserror 2
```

The package never refers to a consumer crate, a consumer table, or an order model. The consumer
adds its own nullable columns and implements `HasOutlet`, `HasRegister`, or `HasShift`. The
package only reads its own tables and the Salakbali contact table.

No foreign key crosses the package boundary. A consumer column is a plain `bigint` with an
index, and the package never joins to it.

## Build

`build.rs` asks Cargo to rebuild when the embedded migration directory changes
([`build.rs:1-7`](../build.rs#L1-L7)):

```rust
for path in ["database/migrations", "tests/database/migrations"] {
    println!("cargo::rerun-if-changed={path}");
}
```

The repository has no `tests/database` directory, so the second path is a no-op today. The
package migration macro is `laravel::db::migrations!` in
[`src/provider.rs:4-4`](../src/provider.rs#L4-L4).

The package has three driver features, `sqlite`, `postgres`, and `mysql`, which only forward to
`laravel-rust` ([`Cargo.toml:48-56`](../Cargo.toml#L48-L56)). The application picks the driver it
needs.

## Sources

- `src/lib.rs:1-36`
- `src/error.rs:1-103`
- `src/events.rs:1-12`
- `src/integration.rs:1-136`
- `src/services/outlets/mod.rs:1-51`
- `src/services/outlets/create.rs:14-37`
- `src/services/outlets/open_register.rs:13-40`
- `src/services/outlets/open_shift.rs:17-85`
- `src/services/outlets/record_cash.rs:16-43`
- `src/services/outlets/close_shift.rs:18-77`
- `src/services/outlets/set_outlet_active.rs:12-18`
- `src/services/outlets/set_register_active.rs:12-22`
- `database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`
- `Cargo.toml:1-66`, `build.rs:1-7`
