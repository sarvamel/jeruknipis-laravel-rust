---
name: jeruknipis-laravel
description: Use when adding outlets, registers, staffed shifts, or cash reconciliation to a Laravel for Rust application with jeruknipis-laravel 0.1.1: create an outlet, open a register, open a shift for a staff contact, record signed cash movements, or close a shift with expected, counted, and difference.
---

# jeruknipis-laravel usage

Package `jeruknipis-laravel` `0.1.1` (commit `2d1453c`, no tag), Rust `1.99`, analyzed
`2026-12-14`.

## 1. Scope

Use this skill when a Laravel for Rust `0.3.0` application must track outlets, cash drawers,
staffed shifts, and the cash reconciliation of a shift. The package supplies `Outlets`,
`Outlet`, `Register`, `Shift`, `ShiftStatus`, `CashCount`, `CashCountKind`, `CashMovement`,
`CashMovementKind`, `NewOutlet`, `NewRegister`, `OpenShift`, `NewCashMovement`, `ShiftSummary`,
`JerukError`, `ShiftClosed`, and the typed integration surface.

Do not use it for orders, payments, product prices, tax calculation, staff schedules, or
denomination count writes. `CashCount` is exported but no service method writes or reads it.
The package depends on Salakbali for staff contacts and Dukupalembang for currency validation.

## 2. Fast path

1. Add `jeruknipis-laravel = "0.1"` with `salakbali-laravel = "0.1"`,
   `dukupalembang-laravel = "0.1"`, and one `laravel-rust` driver feature.
2. Register `SalakbaliServiceProvider` before `JeruknipisServiceProvider`
   (`tests/common/mod.rs:10-11`).
3. Create an outlet with `NewOutlet::new(key, name, timezone, currency)`.
4. Open a register with `open_register(outlet_id, NewRegister::new(key, name))`.
5. Create a `ContactKind::Staff` contact through Salakbali.
6. Open a shift with `OpenShift::new(key, outlet_id, register_id, staff_id, float)`.
7. Record signed movements with `record_cash(shift_id, NewCashMovement::new(kind, amount))`.
8. Close with `close_shift(shift_id, counted_cash)`.

```rust,no_run
use jeruknipis_laravel::{
    CashMovementKind, NewCashMovement, NewOutlet, NewRegister, OpenShift, Outlets,
};
use salakbali_laravel::{ContactKind, Contacts, NewContact};

async fn run() -> laravel::Result<()> {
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
        .record_cash(shift.id, NewCashMovement::new(CashMovementKind::Sale, 50_000))
        .await?;

    let summary = outlets.close_shift(shift.id, 150_000).await?;
    assert_eq!(summary.difference, 0);

    Ok(())
}
```

## 3. Non-negotiable rules

- Keys are trimmed, 1 to 150 bytes, and contain no whitespace
  (`src/support/normalize_key.rs:3-13`).
- Names are trimmed and at most 255 bytes (`src/support/normalize_name.rs:3-13`).
- Timezones are trimmed, at most 64 bytes, and contain no whitespace. They are not checked
  against IANA (`src/support/normalize_timezone.rs:3-15`).
- A currency is exactly three ASCII uppercase letters. Only the code is stored; the exponent is
  not (`src/support/normalize_currency.rs:5-12`).
- Tax and service rates are basis points in `0..=10000`, checked separately
  (`src/support/rate.rs:3-9`).
- The opening float and counted cash are zero or positive. A movement amount is non-zero and may
  have either sign (`src/support/cash.rs:3-9`, `src/support/amount.rs:3-9`).
- A shift requires a Salakbali contact with `kind == ContactKind::Staff`
  (`src/services/outlets/open_shift.rs:42-49`).
- One register has at most one open shift, enforced under a register row lock
  (`src/services/outlets/open_shift.rs:21-62`).
- An inactive outlet rejects new registers and new shifts. An inactive register rejects new
  shifts. Neither blocks cash or closing on an open shift
  (`src/services/outlets/open_register.rs:16-18`,
  `src/services/outlets/open_shift.rs:34-40`).
- `record_cash` and `close_shift` lock the shift row and reject a shift that is not open
  (`src/services/outlets/record_cash.rs:20-25`,
  `src/services/outlets/close_shift.rs:21-26`).
- `close_shift` recomputes expected cash from the opening float and every movement
  (`src/services/outlets/close_shift.rs:34-44`).
- `ShiftClosed` is dispatched after the commit. A listener error follows a durable close
  (`src/services/outlets/close_shift.rs:67-76`).

## 4. Footguns

- **`CashCount` is unused by services.** `close_shift` takes the total counted cash. It never
  reads `jeruknipis_cash_counts`. Writing `CashCount` rows does not affect the close
  (`src/services/outlets/close_shift.rs:18-44`).
- **Kind is a label, not a sign rule.** A `Sale` with a negative amount is accepted. The caller
  owns the sign (`src/models/cash_movement.rs:9-33`).
- **A long reference is `InvalidKey`.** There is no `InvalidReference`
  (`src/support/normalize_reference.rs:15-19`).
- **Staff `active` is not checked.** An inactive staff contact can open a shift
  (`src/services/outlets/open_shift.rs:42-49`).
- **Duplicate pre-checks are unlocked.** A race can surface as `Database` from the unique index,
  not `DuplicateKey` (`src/services/outlets/open_register.rs:23-30`).
- **The outlet is read without a lock in `open_shift`.** A concurrent deactivation can pass the
  active check (`src/services/outlets/open_shift.rs:22-36`).
- **`record_cash` is not idempotent.** A retry can duplicate the movement and add the amount
  twice. Re-read before retrying (`src/services/outlets/record_cash.rs:16-43`).
- **A close retry returns `ShiftClosed`.** If the first close committed, `ShiftClosed` means
  already closed, not broken.
- **`expected_cash` is incremented in SQL.** `close_shift` recomputes it from rows; a movement
  written outside `record_cash` desynchronizes the two
  (`src/services/outlets/record_cash.rs:36-36`).
- **No update methods for outlet details.** Name, timezone, currency, and rates are create-only.
- **Tax plus service can exceed 100 percent.** The two rates have no combined check.

## 5. Reference map

| Need | File |
| --- | --- |
| Exact models, inputs, methods, integration | [references/api.md](references/api.md) |
| Task recipes and a complete day | [references/recipes.md](references/recipes.md) |
| Error contract, pitfalls, retry matrix | [references/errors-and-pitfalls.md](references/errors-and-pitfalls.md) |
| Write paths, locks, schema, event boundary | [references/internals.md](references/internals.md) |
| Versions, features, database, drift | [references/compatibility.md](references/compatibility.md) |
| Coverage ledger, evidence, probes, decisions | [references/evidence.md](references/evidence.md) |

Package docs:

- [Introduction](../../../docs/introduction.md)
- [Installation](../../../docs/installation.md)
- [Usage](../../../docs/usage.md)
- [Architecture](../../../docs/architecture.md)
- [Errors](../../../docs/errors.md)
- [Compatibility](../../../docs/compatibility.md)

## 6. Verification

Run from the package root:

```sh
cargo test -p jeruknipis-laravel --all-targets --features sqlite
cargo test -p jeruknipis-laravel --doc --features sqlite
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

Observed at `2d1453c` on 2026-12-14: 11 outlet tests, 2 integration tests, and 1 doctest pass.
The test harness uses SQLite in memory unless `TEST_DATABASE_URL` is set
(`tests/common/mod.rs:15-28`).

Before claiming a consumer integration works, assert the four values that matter: the shift
status is `Open`, `expected_cash` equals the opening float, a recorded movement changes
`expected_cash`, and the close summary difference equals counted minus expected.
