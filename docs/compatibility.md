# Compatibility

This page records the versions, features, database support, CI matrix, sibling APIs, and known
drift for `jeruknipis-laravel` `0.1.8` (commit `2d1453c`, no tag), analyzed `2026-12-14`.

## Supported versions

| Package | Runtime | Platform | Status |
| --- | --- | --- | --- |
| `0.1.8` | Rust 1.99 or newer, edition 2024 | Linux CI; any platform the framework supports | Supported |
| `0.1.0` | Not analyzed in this pass | Not tested | Untested |

Only `0.1.8` was analyzed. No API claim is made for `0.1.0`. The manifest declares
`version = "0.1.8"`, `edition = "2024"`, and `rust-version = "1.99"`
([`Cargo.toml:1-5`](../Cargo.toml#L1-L5)).

## Features

| Feature | Forwards to | Use |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | SQLite applications and docs.rs |
| `postgres` | `laravel-rust/database-postgres` | PostgreSQL applications |
| `mysql` | `laravel-rust/database-mysql` | MySQL applications |

Source: [`Cargo.toml:48-56`](../Cargo.toml#L48-L56). The package itself builds with
`default-features = false` on `laravel-rust` and enables only `database`
([`Cargo.toml:41-46`](../Cargo.toml#L41-L46)).

Enable one driver in the application. Enabling several is supported by Cargo but is rarely what
a single-connection application wants.

## Peer dependencies

| Dependency | Range in manifest | Resolved at analysis | Required |
| --- | --- | --- | --- |
| `laravel-rust` | `0.3.0` | `0.3.0` (`Cargo.lock:1706-1709`) | Yes |
| `salakbali-laravel` | `0.1.8` | `0.1.8` (`Cargo.lock:3126-3129`) | Yes, for staff lookup |
| `dukupalembang-laravel` | `0.1.8` | `0.1.8` (`Cargo.lock:807-810`) | Yes, for currency validation |
| `serde` | `1` | `1.0.230` (`Cargo.lock:3193-3196`) | Yes, for the model enums |
| `thiserror` | `2` | `2.0.21` (`Cargo.lock:3522-3525`) | Yes, for `JerukError` |

The `salakbali` dependency is a runtime requirement for `open_shift`, not only a type
dependency. The provider must be registered.

## Database

| Database | CI version | Driver feature | Notes |
| --- | --- | --- | --- |
| SQLite | In-memory in the test job | `sqlite` | Default in the test harness |
| PostgreSQL | `postgres:18-alpine` | `postgres` | CI job `postgres` |
| MySQL | `mysql:8.4` | `mysql` | CI job `mysql` |

Source: [`.github/workflows/ci.yml:19-120`](../.github/workflows/ci.yml#L19-L120).

The schema uses the framework schema builder only. The one-open-shift rule uses a row lock, so
the database must support `SELECT ... FOR UPDATE`; SQLite serializes writers at the database
level.

## CI matrix

| Job | What it runs |
| --- | --- |
| `Test (SQLite)` | Format, Clippy, tests, doctests, all features, docs, package dry run |
| `Test (PostgreSQL)` | Tests and doctests against PostgreSQL 18 |
| `Test (MySQL)` | Tests and doctests against MySQL 8.4 |
| `Playground smoke test` | `cargo test -p playground` |
| `MSRV (1.99)` | `cargo check` on Rust 1.99.0, with and without PostgreSQL |
| `Package` | `cargo package --list` |

Source: [`.github/workflows/ci.yml:19-164`](../.github/workflows/ci.yml#L19-L164). The SQLite job
runs `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
`cargo test -p jeruknipis-laravel --all-targets --features sqlite`,
`cargo test -p jeruknipis-laravel --doc --features sqlite`,
`cargo check -p jeruknipis-laravel --all-features`,
`RUSTDOCFLAGS="-D warnings" cargo doc --no-deps -p jeruknipis-laravel --features sqlite`, and
`cargo publish -p jeruknipis-laravel --dry-run --features sqlite`
([`.github/workflows/ci.yml:34-53`](../.github/workflows/ci.yml#L34-L53)).

## Sibling API surface used

| Call | Package | Source |
| --- | --- | --- |
| `Contacts::new()` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:42` |
| `Contacts::find_by_id(ContactId)` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:42-45` |
| `ContactKind::Staff` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:47` |
| `ContactId::new(i64)` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:43` |
| `Currency::new(code, 0)` | `dukupalembang-laravel` | `src/support/normalize_currency.rs:6` |
| `Currency::code()` | `dukupalembang-laravel` | `src/support/normalize_currency.rs:11` |

The package uses the typed contact lookup from Salakbali `0.1.8`, not a direct query. The lookup
does not filter by `active`.

## Version notes

`CHANGELOG.md` records `0.1.8` and `0.1.0`; it has no `0.1.1` entry
([`CHANGELOG.md:7-16`](../CHANGELOG.md#L7-L16)). The crate is `0.1.8`. The `0.1.1` release
commit `13e5bc8` changed only `Cargo.toml`.

The `0.1.1` line includes changes that are not in the changelog:

- `8b4c3db`: enforce outlet and register activation.
- `fd995cc`: read contacts through the owner lookup.
- `bd76df5`: expose the consumer integration surface.
- `20100db`: split aggregate models and support modules.
- `5a73adb`: depend on the published crates instead of local paths.

Treat the source and this documentation as the contract for `0.1.8`, not the changelog.

## Potential drift

| ID | Observation | Effect |
| --- | --- | --- |
| D-001 | `CashCount` and `jeruknipis_cash_counts` have no service method | Consumers must write and read the model directly |
| D-002 | Changelog has no `0.1.1` entry | Do not infer `0.1.1` features from it |
| D-003 | `CashMovementKind::Float` is never written by a service | `open_shift` stores the float on the shift |
| D-004 | A long reference raises `InvalidKey` | The variant names a key, not a reference |
| D-005 | Staff lookup ignores the contact `active` flag | An inactive staff contact can open a shift |
| D-006 | Duplicate pre-checks run without a lock | A concurrent duplicate can surface as `Database` |
| D-007 | `open_shift` reads the outlet without a lock | A concurrent deactivation can pass the check |
| D-008 | `close_shift` recomputes expected cash from movements | A row written outside `record_cash` changes the result |
| D-009 | Tax and service rates are checked separately | Their sum can exceed 10,000 basis points |
| D-010 | Timezone is not checked against IANA | An unknown zone string is stored |
| D-011 | Currency exponent is discarded | Only the three-letter code is stored |
| D-012 | No update method for outlet details | Name, timezone, currency, and rates are create-only |
| D-013 | Event dispatch follows the commit | A listener failure leaves a closed shift and an error |
| D-014 | `build.rs` watches a test migration path that is absent | The second rerun path is a no-op |

These are behavior notes, not defects to fix inside a documentation change. Report a drift only
when a later release changes it.

## Upgrade checklist

- [ ] Pin `laravel-rust` 0.3.0 and one driver feature.
- [ ] Pin `salakbali-laravel` and `dukupalembang-laravel` 0.1.
- [ ] Register `SalakbaliServiceProvider` before `JeruknipisServiceProvider`.
- [ ] Run migrations and confirm the five tables.
- [ ] Check the contact kind before opening a shift.
- [ ] Check unfinished orders before closing a shift.
- [ ] Add a consumer idempotency guard around `record_cash`.
- [ ] Treat `ShiftClosed` on a close retry as already closed.
- [ ] Run the SQLite, PostgreSQL, or MySQL suite for the chosen driver.

## Sources

- `Cargo.toml:1-66`, `Cargo.lock` named entries
- `CHANGELOG.md:1-16`
- `.github/workflows/ci.yml:1-164`
- `justfile:1-76`
- `tests/common/mod.rs:1-34`
- `src/services/outlets/open_shift.rs:42-49`
- `src/support/normalize_currency.rs:5-12`
- `git log --oneline`, `git show --stat 13e5bc8`
