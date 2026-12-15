# jeruknipis-laravel-rust

Outlets, registers, shifts, and cash reconciliation for
[Laravel for Rust](https://crates.io/crates/laravel-rust). The package stores money as integer
minor units and keeps the cash history of every shift. It does not know about orders, payments,
product prices, or staff schedules.

- Crate: `jeruknipis-laravel` `0.1.8` (commit `2d1453c`, no tag)
- Provider: `JeruknipisServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Tables: `jeruknipis_outlets`, `jeruknipis_registers`, `jeruknipis_shifts`,
  `jeruknipis_cash_counts`, `jeruknipis_cash_movements`

## What it owns

| Table | Row | Meaning |
| --- | --- | --- |
| `jeruknipis_outlets` | `Outlet` | A place that sells, with its timezone, currency, and default rates |
| `jeruknipis_registers` | `Register` | A cash drawer inside one outlet |
| `jeruknipis_shifts` | `Shift` | A staffed period on one register |
| `jeruknipis_cash_counts` | `CashCount` | One denomination count during a shift |
| `jeruknipis_cash_movements` | `CashMovement` | One signed cash change on an open shift |

Schema: [`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs`](database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs).

`CashCount` and its table are exported, but no service method writes or reads a cash count. The
closing count is the `counted_cash` argument to `close_shift`. See
[Things to know](#things-to-know).

## Install

The package depends on `salakbali-laravel` for staff contacts and on `dukupalembang-laravel` for
currency validation.

```toml
[dependencies]
jeruknipis-laravel = "0.1"
salakbali-laravel = "0.1"
dukupalembang-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-sqlite"] }
```

Register the Salakbali provider before the Jeruknipis provider. `open_shift` reads contacts
through `salakbali` at runtime.

```rust
use jeruknipis_laravel::JeruknipisServiceProvider;
use laravel::Application;
use salakbali_laravel::SalakbaliServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(SalakbaliServiceProvider);
        providers.add(JeruknipisServiceProvider);
    })
    .create();
```

The order matches the test harness at [`tests/common/mod.rs:6-13`](tests/common/mod.rs#L6-L13).
The provider adds the package migration directory through `laravel::db::migrations!`
([`src/provider.rs:4-14`](src/provider.rs#L4-L14)). Run the application migrations after
registration. The package does not choose a database driver; the application enables one on its
own `laravel-rust` dependency.

## Quick start

Create an outlet, open a register, pick a staff contact, and open a shift.

```rust
use jeruknipis_laravel::{NewOutlet, NewRegister, OpenShift, Outlets};
use salakbali_laravel::{ContactKind, Contacts, NewContact};

async fn open_first_shift() -> laravel::Result<()> {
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
        .open_shift(OpenShift::new("shift-1", outlet.id, register.id, staff.id, 100_000))
        .await?;

    assert_eq!(shift.expected_cash, 100_000);
    Ok(())
}
```

The shift starts with `expected_cash` equal to the opening float
([`src/services/outlets/open_shift.rs:64-80`](src/services/outlets/open_shift.rs#L64-L80)).

## Record cash

A movement is a signed integer. A sale is positive; a refund, payout, or drop is negative. The
kind is a label and does not set the sign, so the caller owns that rule.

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
```

`record_cash` locks the shift, rejects a closed shift, inserts the movement, and increments
`expected_cash` in the same transaction
([`src/services/outlets/record_cash.rs:16-43`](src/services/outlets/record_cash.rs#L16-L43)).
An amount of zero is rejected before the transaction starts.

## Close a shift

`close_shift` takes the counted cash, recomputes the expected cash from the opening float and
every movement, and stores both values plus the difference.

```rust
let summary = outlets.close_shift(shift.id, 140_000).await?;

assert_eq!(summary.expected_cash, 140_000);
assert_eq!(summary.counted_cash, 140_000);
assert_eq!(summary.difference, 0);
assert_eq!(summary.movements.len(), 2);
```

The shift row becomes `Closed`; a later `record_cash` or `close_shift` returns
`JerukError::ShiftClosed`. The `ShiftClosed` event is dispatched after the transaction commits
([`src/services/outlets/close_shift.rs:67-76`](src/services/outlets/close_shift.rs#L67-L76)).
A listener failure therefore returns an error after the close is durable; a retry sees
`ShiftClosed`.

The package does not know whether an order is still open. The caller checks unfinished orders
before closing a shift, because the package does not depend on the order package.

## Lifecycle

```text
outlet:    active <-> inactive
register:  active <-> inactive
shift:     open -> closed
```

- An inactive outlet rejects new registers and new shifts.
- An inactive register rejects new shifts.
- Neither flag blocks cash movements or closing on a shift that is already open.
- Deactivation only flips the flag. History and point rows stay.
- A closed shift cannot be reopened or deleted.

`set_outlet_active` and `set_register_active` change the flag and return the stored row
([`src/services/outlets/set_outlet_active.rs:12-18`](src/services/outlets/set_outlet_active.rs#L12-L18),
[`src/services/outlets/set_register_active.rs:12-22`](src/services/outlets/set_register_active.rs#L12-L22)).

## Rules

| Value | Rule | Source |
| --- | --- | --- |
| Outlet key | Trimmed, 1 to 150 bytes, no whitespace, unique across outlets | `src/support/normalize_key.rs:3-13` |
| Outlet name | Trimmed, 1 to 255 bytes | `src/support/normalize_name.rs:3-13` |
| Timezone | Trimmed, 1 to 64 bytes, no whitespace; not checked against IANA | `src/support/normalize_timezone.rs:3-15` |
| Currency | Trimmed, exactly three ASCII uppercase letters; exponent not stored | `src/support/normalize_currency.rs:5-12` |
| Tax and service rate | `0..=10000` basis points, checked separately | `src/support/rate.rs:3-9` |
| Register key | Same key rule, unique within its outlet | `src/services/outlets/open_register.rs:20-30` |
| Shift key | Same key rule, unique across shifts | `src/support/normalize_key.rs:3-13` |
| Opening float | Zero or positive | `src/support/cash.rs:3-9` |
| Counted cash | Zero or positive | `src/support/cash.rs:3-9` |
| Movement amount | Non-zero, any sign | `src/support/amount.rs:3-9` |
| Reference | Trimmed, empty becomes `None`, at most 255 bytes | `src/support/normalize_reference.rs:3-22` |
| Staff contact | Must exist and be `ContactKind::Staff`; `active` is not checked | `src/services/outlets/open_shift.rs:42-49` |
| Open shift | At most one per register, checked under a register row lock | `src/services/outlets/open_shift.rs:21-62` |

The database uses `varchar(191)` for keys and `varchar(255)` for names, timezones, and
references ([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:5-90`](database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L5-L90)).
The application limits are lower for keys (150) and timezones (64), so the database constraints
do not replace the validators.

## API

`Outlets` is a zero-size service. Every method takes `&self`; create one value and reuse it.

| Method | Returns | Source |
| --- | --- | --- |
| `create(NewOutlet)` | `Outlet` | `src/services/outlets/create.rs:14` |
| `open_register(outlet_id, NewRegister)` | `Register` | `src/services/outlets/open_register.rs:13` |
| `open_shift(OpenShift)` | `Shift` | `src/services/outlets/open_shift.rs:17` |
| `record_cash(shift_id, NewCashMovement)` | `()` | `src/services/outlets/record_cash.rs:16` |
| `close_shift(shift_id, counted_cash)` | `ShiftSummary` | `src/services/outlets/close_shift.rs:18` |
| `set_outlet_active(outlet_id, bool)` | `Outlet` | `src/services/outlets/set_outlet_active.rs:12` |
| `set_register_active(register_id, bool)` | `Register` | `src/services/outlets/set_register_active.rs:12` |
| `find_outlet(outlet_id)` | `Option<Outlet>` | `src/services/outlets/find.rs:8` |
| `registers(outlet_id)` | `Vec<Register>` | `src/services/outlets/find.rs:13` |
| `find_register(register_id)` | `Option<Register>` | `src/services/outlets/find.rs:22` |
| `find_shift(shift_id)` | `Option<Shift>` | `src/services/outlets/find.rs:27` |
| `cash_movements(shift_id)` | `Vec<CashMovement>` | `src/services/outlets/find.rs:32` |

The integration methods (`find_outlet_by_id`, `outlet_for`, `find_register_by_id`,
`register_for`, `find_shift_by_id`, `shift_for`, `outlets_by_ids`, `registers_by_ids`,
`shifts_by_ids`) are described in [Consumer integration](#consumer-integration).

## Consumer integration

A consumer table refers to an outlet, register, or shift through a nullable `i64` column. The
package supplies typed IDs, traits, column helpers, and batch loaders so the consumer never
queries the package tables directly.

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
```

```rust
let outlet = outlets.outlet_for(&order).await?;
```

The traits are `HasOutlet`, `HasRegister`, and `HasShift`
([`src/integration.rs:102-118`](src/integration.rs#L102-L118)). The column helpers add an indexed
nullable `bigint` column:

```rust
tx.schema().create("orders", |table| {
    table.id();
    jeruknipis_laravel::outlet_column(table);
    jeruknipis_laravel::register_column(table);
    jeruknipis_laravel::shift_column(table);
});
```

The helpers add no foreign key. The package never references a consumer table, so the dependency
direction stays one way: consumers import the package, not the reverse.

## Errors

Every failure is a `JerukError`. The variants fall into four groups:

- Input shape: `InvalidKey`, `InvalidName`, `InvalidTimezone`, `InvalidCurrency`, `InvalidRate`,
  `InvalidAmount`.
- Missing row: `OutletNotFound`, `RegisterNotFound`, `ShiftNotFound`, `StaffNotFound`.
- State: `OutletInactive`, `RegisterInactive`, `RegisterOutletMismatch`, `ShiftAlreadyOpen`,
  `ShiftClosed`, `NotStaff`.
- Storage: `DuplicateKey`, `Database`.

`Database` wraps framework errors, including a failing contact lookup from `salakbali`. The full
contract and retry rules are in [docs/errors.md](docs/errors.md).

## Things to know

- `CashCount` is a read model with no service method. `close_shift` accepts the counted cash as
  an argument and never reads `jeruknipis_cash_counts`
  ([`src/services/outlets/close_shift.rs:18-44`](src/services/outlets/close_shift.rs#L18-L44)).
- `CashMovementKind` is a label. `record_cash` accepts a negative `Sale` or a positive `Refund`;
  the package does not enforce a sign per kind ([`src/models/cash_movement.rs:9-33`](src/models/cash_movement.rs#L9-L33)).
- `normalize_reference` reports a reference longer than 255 bytes as `InvalidKey`, not a
  reference-specific error ([`src/support/normalize_reference.rs:15-19`](src/support/normalize_reference.rs#L15-L19)).
- The staff lookup checks the contact kind but not the contact `active` flag, so an inactive
  staff contact can open a shift.
- The outlet row is read without a lock in `open_shift`; the register row is locked. A concurrent
  outlet deactivation can pass the active check.
- Duplicate checks run before insert without a lock. The unique indexes still reject duplicates,
  but a race surfaces as `Database`, not `DuplicateKey`.
- There is no method to update an outlet name, timezone, currency, or rate; only the active flag
  changes.
- The tax rate and the service charge are validated separately. Their sum can exceed 10,000 basis
  points.
- `CHANGELOG.md` records `0.1.8` and `0.1.0`; it has no `0.1.1` entry. Activation and the typed
  contact lookup are not listed there. Treat the source as the contract.

## Tests

```sh
cargo test -p jeruknipis-laravel --all-targets --features sqlite
cargo test -p jeruknipis-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Observed at `2d1453c` on 2026-12-14: 11 outlet tests, 2 integration tests, and 1 doctest pass;
formatting and Clippy are clean. PostgreSQL and MySQL were not run locally; CI covers them.

## Compatibility

| Item | Value |
| --- | --- |
| Crate | `0.1.8` |
| Rust | 1.99 or newer, edition 2024 |
| Framework | `laravel-rust` 0.3.0 |
| Database | SQLite, PostgreSQL, MySQL |
| Features | `sqlite`, `postgres`, `mysql` |

The package version is `0.1.8` ([`Cargo.toml:1-5`](Cargo.toml#L1-L5)). See
[docs/compatibility.md](docs/compatibility.md) for the CI matrix and version notes.

## Documentation

| Page | Contents |
| --- | --- |
| [docs/introduction.md](docs/introduction.md) | The model and what the package does not do |
| [docs/installation.md](docs/installation.md) | Dependencies, providers, migrations, verification |
| [docs/usage.md](docs/usage.md) | Task-by-task calls and a complete day |
| [docs/architecture.md](docs/architecture.md) | Schema, write paths, concurrency, event boundary |
| [docs/errors.md](docs/errors.md) | Every variant, recovery, and retry rules |
| [docs/compatibility.md](docs/compatibility.md) | Versions, features, database support, drift |

The agent skill is in
[.opencode/skills/jeruknipis-laravel/SKILL.md](.opencode/skills/jeruknipis-laravel/SKILL.md).

## License

MIT. See [LICENSE.md](LICENSE.md).
