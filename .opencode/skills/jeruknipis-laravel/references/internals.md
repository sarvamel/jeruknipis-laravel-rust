# Internals

This page is the implementation reference for `jeruknipis-laravel` `0.1.1` at commit `2d1453c`:
module layout, schema, transaction bodies, locks, the event boundary, and the error boundary.

## Module layout

```text
src/
├── lib.rs                  crate docs, module list, public re-exports
├── provider.rs             migrations! and discover
├── error.rs                JerukError, JerukResult, unpack
├── events.rs               ShiftClosed
├── integration.rs          typed IDs, traits, column helpers
├── models/
│   ├── mod.rs
│   ├── outlet.rs
│   ├── register.rs
│   ├── shift.rs
│   ├── cash_count.rs
│   └── cash_movement.rs
├── services/
│   ├── mod.rs
│   └── outlets/
│       ├── mod.rs          Outlets, outlet, lock_register, lock_shift
│       ├── create.rs
│       ├── open_register.rs
│       ├── open_shift.rs
│       ├── record_cash.rs
│       ├── close_shift.rs
│       ├── set_outlet_active.rs
│       ├── set_register_active.rs
│       ├── find.rs
│       └── integration.rs
└── support/
    ├── mod.rs
    ├── amount.rs
    ├── cash.rs
    ├── rate.rs
    ├── normalize_currency.rs
    ├── normalize_key.rs
    ├── normalize_name.rs
    ├── normalize_reference.rs
    ├── normalize_timezone.rs
    └── types/
        ├── mod.rs
        ├── new_outlet.rs
        ├── new_register.rs
        ├── open_shift.rs
        ├── new_cash_movement.rs
        └── shift_summary.rs
```

The module tree is private. The public surface is the re-export list in
[`src/lib.rs:27-36`](../../../../src/lib.rs#L27-L36). There is one service type, `Outlets`, split
across files by method.

## Schema

The migration is
[`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`](../../../../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L1-L92).
All five tables are created in one `migrate` function. A failure stops the sequence, but the
framework decides whether earlier tables in the same migration roll back.

### Outlets

[`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:5-17`](../../../../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L5-L17)

| Column | Definition | Note |
| --- | --- | --- |
| `id` | `table.id()` | Big integer primary key |
| `key` | `string(191)` unique | Global uniqueness |
| `name` | `string` | Defaults to `varchar(255)` |
| `timezone` | `string` | Defaults to `varchar(255)`; validator caps at 64 bytes |
| `currency` | `string(3)` | Three characters |
| `tax_rate_bps` | `big_integer` default 0 | No database range check |
| `service_charge_bps` | `big_integer` default 0 | No database range check |
| `active` | `boolean` default `true` | |
| `created_at`, `updated_at` | `timestamps()` | |

### Registers

[`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:19-33`](../../../../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L19-L33)

| Column | Definition | Note |
| --- | --- | --- |
| `id` | `table.id()` | |
| `outlet_id` | `foreign_id` to `jeruknipis_outlets`, cascade on delete | |
| `key` | `string(191)` | Unique with `outlet_id` |
| `name` | `string` | |
| `active` | `boolean` default `true` | |
| `created_at`, `updated_at` | `timestamps()` | |

Unique index: `(outlet_id, key)`.

### Shifts

[`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:35-59`](../../../../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L35-L59)

| Column | Definition | Note |
| --- | --- | --- |
| `id` | `table.id()` | |
| `key` | `string(191)` unique | Global uniqueness |
| `outlet_id` | `foreign_id`, cascade | |
| `register_id` | `foreign_id`, cascade | |
| `staff_contact_id` | `big_integer` | No foreign key; owned by Salakbali |
| `status` | `string` | `open` or `closed` |
| `opened_at` | `timestamp` | |
| `closed_at` | `timestamp` nullable | |
| `opening_float` | `big_integer` default 0 | |
| `expected_cash` | `big_integer` default 0 | |
| `counted_cash` | `big_integer` nullable | |
| `difference` | `big_integer` nullable | |
| `created_at`, `updated_at` | `timestamps()` | |

Index: `(register_id, status)`, not unique. The one-open-shift rule is a lock and a read, not an
index constraint.

### Cash counts

[`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:61-75`](../../../../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L61-L75)

| Column | Definition | Note |
| --- | --- | --- |
| `id` | `table.id()` | |
| `shift_id` | `foreign_id` to `jeruknipis_shifts`, cascade | |
| `kind` | `string` | `opening`, `closing`, or `spot` |
| `denomination` | `big_integer` | Minor units |
| `count` | `big_integer` | Number of notes or coins |
| `created_at` | `timestamp` | No `updated_at` |

Index: `(shift_id, kind)`. No service method touches this table.

### Cash movements

[`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:77-91`](../../../../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L77-L91)

| Column | Definition | Note |
| --- | --- | --- |
| `id` | `table.id()` | Write order |
| `shift_id` | `foreign_id`, cascade | |
| `kind` | `string` | `sale`, `refund`, `payout`, `drop`, or `float` |
| `amount` | `big_integer` | Signed; database has no range check |
| `reference` | `string` nullable | Database default 255 |
| `created_at` | `timestamp` | No `updated_at` |

Index: `shift_id`.

## Shared loaders

[`src/services/outlets/mod.rs:27-51`](../../../../src/services/outlets/mod.rs#L27-L51)

| Function | Query | Missing row |
| --- | --- | --- |
| `outlet(id)` | `Outlet` by ID, no lock | `OutletNotFound` |
| `lock_register(id)` | `Register` by ID, `lock_for_update` | `RegisterNotFound` |
| `lock_shift(id)` | `Shift` by ID, `lock_for_update` | `ShiftNotFound` |

`outlet` is used by `open_register`, `open_shift`, and `set_outlet_active`. The register loader is
used only by `open_shift`; the shift loader by `record_cash` and `close_shift`.

## Transaction bodies

### `open_shift`

[`src/services/outlets/open_shift.rs:17-85`](../../../../src/services/outlets/open_shift.rs#L17-L85)

Outside the transaction:

1. `normalize_key`.
2. `cash(opening_float)`.

Inside the transaction:

1. Load the outlet without a lock.
2. Lock the register row.
3. Reject a register that belongs to another outlet.
4. Reject an inactive outlet.
5. Reject an inactive register.
6. Look up the staff contact and reject a non-staff contact.
7. Check the global shift key.
8. Check for an open shift on the register.
9. Insert the shift with `expected_cash = opening_float`.

The register lock covers steps 8 and 9. The outlet read in step 1 is not covered; a concurrent
deactivation can pass step 4 before it commits.

### `record_cash`

[`src/services/outlets/record_cash.rs:16-43`](../../../../src/services/outlets/record_cash.rs#L16-L43)

Outside the transaction:

1. `amount(input.amount)` rejects zero.
2. `normalize_reference` trims, maps empty to `None`, caps at 255 bytes.

Inside the transaction:

1. Lock the shift row.
2. Reject a shift whose status is not `Open`.
3. Insert the movement.
4. `update!(shift { expected_cash += amount })`.

The increment is SQL-side, so two writers do not read-modify-write in Rust. The shift lock
serializes them anyway.

### `close_shift`

[`src/services/outlets/close_shift.rs:18-77`](../../../../src/services/outlets/close_shift.rs#L18-L77)

Outside the transaction:

1. `cash(counted_cash)` rejects a negative count.

Inside the transaction:

1. Lock the shift row.
2. Reject a shift whose status is not `Open`.
3. Load movements ordered by ID.
4. Start from `opening_float`.
5. `checked_add` each amount; overflow returns `InvalidAmount(movement.amount)`.
6. `checked_sub` for the difference; overflow returns `InvalidAmount(counted_cash)`.
7. Write `status`, `closed_at`, `expected_cash`, `counted_cash`, `difference`.
8. Return `ShiftSummary` with the shift and movements.

After the transaction:

1. `unpack` restores a typed error or wraps the framework error.
2. Dispatch `ShiftClosed`.
3. Return the summary.

A dispatch error is converted by `impl From<laravel::Error> for JerukError` and returned as
`Database`. The close is already committed.

## Lock inventory

| Path | Lock | What it serializes |
| --- | --- | --- |
| `open_shift` | `SELECT ... FOR UPDATE` on one register | Open-shift check and insert |
| `record_cash` | `SELECT ... FOR UPDATE` on one shift | Movement insert and expected-cash increment |
| `close_shift` | `SELECT ... FOR UPDATE` on one shift | Close and late movement |
| `create`, `open_register`, `set_*`, reads | None | Nothing |

Lock order: only `open_shift` takes more than one row, and it takes the register first, then reads
the outlet without a lock. No path takes the outlet lock and then a register lock. A cycle would
need two different orders; there is only one.

SQLite ignores `FOR UPDATE` in most configurations but serializes writers at the database level.
PostgreSQL and MySQL take the row lock.

## Event boundary

`ShiftClosed` is the only event
([`src/events.rs:5-12`](../../../../src/events.rs#L5-L12)):

```rust
pub struct ShiftClosed {
    pub shift_id: i64,
    pub outlet_id: i64,
}
```

It carries raw `i64` IDs, not the typed IDs from the integration surface. It is dispatched after
the transaction callback returns and the framework commits
([`src/services/outlets/close_shift.rs:67-76`](../../../../src/services/outlets/close_shift.rs#L67-L76)).
No event is dispatched for outlet, register, shift-open, or movement writes.

A listener that needs the counted cash must re-read the shift. The event does not carry the cash
values.

## Error boundary

The transaction closures use `laravel::Result<T>` because the framework's transaction helper takes
that error type. `unpack` converts back
([`src/error.rs:96-102`](../../../../src/error.rs#L96-L102)):

- a downcastable `JerukError` is cloned and returned;
- everything else becomes `JerukError::Database`.

`normalize_currency` is the one place that maps a dependency error before a transaction
([`src/support/normalize_currency.rs:5-12`](../../../../src/support/normalize_currency.rs#L5-L12)).
A `SalakError` raised by the contact lookup inside `open_shift` does not get the same treatment; it
arrives as `Database`.

## Build script

[`build.rs:1-7`](../../../../build.rs#L1-L7)

```rust
fn main() {
    for path in ["database/migrations", "tests/database/migrations"] {
        println!("cargo::rerun-if-changed={path}");
    }
}
```

Only the first path exists. The second is a no-op until the repository adds one.

## Dependency direction

```text
consumer
  └── jeruknipis-laravel
        ├── laravel-rust 0.3.0      framework and database
        ├── salakbali-laravel 0.1.0 staff contacts
        ├── dukupalembang-laravel 0.1.0 currency validation
        ├── serde 1                 enum derives
        └── thiserror 2             JerukError
```

The package depends on Salakbali and Dukupalembang. Neither depends on Jeruknipis. No consumer
crate is named anywhere in `src/`, `tests/`, or `database/`. The consumer adds its own nullable
columns and implements the traits; the package never reads a consumer table.

## What the tests prove

`tests/outlets.rs` has 11 tests. They exercise one open shift per register
([`tests/outlets.rs:39-68`](../../../../tests/outlets.rs#L39-L68)), reconciliation
([`tests/outlets.rs:70-109`](../../../../tests/outlets.rs#L70-L109)), shortages
([`tests/outlets.rs:111-127`](../../../../tests/outlets.rs#L111-L127)), rejection after close
([`tests/outlets.rs:129-152`](../../../../tests/outlets.rs#L129-L152)), outlet mismatch
([`tests/outlets.rs:154-169`](../../../../tests/outlets.rs#L154-L169)), non-staff contacts
([`tests/outlets.rs:171-188`](../../../../tests/outlets.rs#L171-L188)), rate and currency
validation ([`tests/outlets.rs:190-207`](../../../../tests/outlets.rs#L190-L207)), register key
scope ([`tests/outlets.rs:209-230`](../../../../tests/outlets.rs#L209-L230)), and activation
([`tests/outlets.rs:232-294`](../../../../tests/outlets.rs#L232-L294)).

`tests/integration.rs` has 2 tests: trait-based lookup
([`tests/integration.rs:35-72`](../../../../tests/integration.rs#L35-L72)) and batch loading
([`tests/integration.rs:74-90`](../../../../tests/integration.rs#L74-L90)).

No test covers a concurrent duplicate race, a concurrent outlet deactivation, a `Database` error,
or a `CashCount` row. Those behaviors are read from the source, not observed.

## Sources

- `src/lib.rs:1-36`, `src/error.rs:1-103`, `src/events.rs:1-12`,
  `src/integration.rs:1-136`, `src/provider.rs:1-15`, `build.rs:1-7`
- `src/models/*.rs`, `src/support/*.rs`, `src/support/types/*.rs`
- `src/services/outlets/mod.rs:1-51`, `src/services/outlets/find.rs:1-39`,
  `src/services/outlets/integration.rs:1-91`
- `src/services/outlets/create.rs:14-37`, `src/services/outlets/open_register.rs:13-40`,
  `src/services/outlets/open_shift.rs:17-85`, `src/services/outlets/record_cash.rs:16-43`,
  `src/services/outlets/close_shift.rs:18-77`,
  `src/services/outlets/set_outlet_active.rs:12-18`,
  `src/services/outlets/set_register_active.rs:12-22`
- `database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`
- `tests/outlets.rs:1-294`, `tests/integration.rs:1-90`, `tests/common/mod.rs:1-34`
