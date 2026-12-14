# Compatibility

Version, feature, database, and drift reference for `jeruknipis-laravel` `0.1.1` at commit
`2d1453c`. No git tag exists, so the commit is the anchor.

## Versions

| Item | Value | Source |
| --- | --- | --- |
| Package | `0.1.1` | `Cargo.toml:1-5` |
| Rust | 1.99 or newer | `Cargo.toml:1-5` |
| Edition | 2024 | `Cargo.toml:1-5` |
| Framework | `laravel-rust` 0.3.0 | `Cargo.toml:41-46` |
| `salakbali-laravel` | 0.1.0 | `Cargo.toml:45-46` |
| `dukupalembang-laravel` | 0.1.0 | `Cargo.toml:45-46` |
| `serde` | 1 | `Cargo.toml:43-43` |
| `thiserror` | 2 | `Cargo.toml:44-44` |

Resolved versions in `Cargo.lock`:

| Crate | Version | Lock lines |
| --- | --- | --- |
| `laravel-rust` | 0.3.0 | `Cargo.lock:1706-1709` |
| `salakbali-laravel` | 0.1.0 | `Cargo.lock:3126-3129` |
| `dukupalembang-laravel` | 0.1.0 | `Cargo.lock:807-810` |
| `serde` | 1.0.230 | `Cargo.lock:3193-3196` |
| `thiserror` | 2.0.21 | `Cargo.lock:3522-3525` |

Only `0.1.1` was analyzed. No claim is made for `0.1.0`.

## Features

| Feature | Forwards to | Use |
| --- | --- | --- |
| `sqlite` | `laravel-rust/database-sqlite` | SQLite and docs.rs |
| `postgres` | `laravel-rust/database-postgres` | PostgreSQL |
| `mysql` | `laravel-rust/database-mysql` | MySQL |

Source: `Cargo.toml:48-56`. The package builds against `laravel-rust` with
`default-features = false, features = ["database"]` (`Cargo.toml:41-46`) and adds a driver only
through a feature. Enable one driver in the application.

## Database support

| Database | CI image or setting | Lock behavior |
| --- | --- | --- |
| SQLite | `sqlite::memory:` in the test job | Writers serialize; `FOR UPDATE` is not a row lock |
| PostgreSQL | `postgres:18-alpine` | `FOR UPDATE` takes the row lock |
| MySQL | `mysql:8.4` | `FOR UPDATE` takes the row lock |

CI runs the same suite on all three
(`.github/workflows/ci.yml:19-120`). Local probes in this pass used SQLite only; PostgreSQL and
MySQL were not run on this machine.

## CI jobs

| Job | Runs |
| --- | --- |
| `Test (SQLite)` | fmt, clippy, tests, doctests, all-features check, docs, package dry run |
| `Test (PostgreSQL)` | tests and doctests against PostgreSQL 18 |
| `Test (MySQL)` | tests and doctests against MySQL 8.4 |
| `Playground smoke test` | `cargo test -p playground` |
| `MSRV (1.99)` | `cargo check` on Rust 1.99.0, with and without `postgres` |
| `Package` | `cargo package --list` |

Source: `.github/workflows/ci.yml:19-164`. The SQLite steps are
`.github/workflows/ci.yml:34-53`; the MSRV steps are `.github/workflows/ci.yml:137-153`.

## Sibling APIs used

| Call | Owner | Call site |
| --- | --- | --- |
| `Contacts::new()` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:42-42` |
| `Contacts::find_by_id(ContactId)` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:42-45` |
| `ContactId::new(i64)` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:43-43` |
| `ContactKind::Staff` | `salakbali-laravel` | `src/services/outlets/open_shift.rs:47-47` |
| `Currency::new(code, exponent)` | `dukupalembang-laravel` | `src/support/normalize_currency.rs:6-6` |
| `Currency::code()` | `dukupalembang-laravel` | `src/support/normalize_currency.rs:11-11` |

The contact lookup is the typed `find_by_id` method, not a raw query. It returns `Option`; the
package maps `None` to `StaffNotFound`. The lookup does not filter by `active`.

`Currency::new` requires three ASCII uppercase letters and an exponent at most 3. The package
passes `0` and stores only `code()`.

## Version notes

`CHANGELOG.md` ends at `0.1.0` dated 2026-12-11 (`CHANGELOG.md:7-16`). The crate is `0.1.1`,
released by commit `13e5bc8`, which changes only `Cargo.toml` (`git show --stat 13e5bc8`).

Changes after the `0.1.0` changelog entry, from `git log --oneline`:

| Commit | Change | Documented here |
| --- | --- | --- |
| `8b4c3db` | Enforce outlet and register activation | Yes |
| `fd995cc` | Read contacts through the owner lookup | Yes |
| `bd76df5` | Expose a consumer integration surface | Yes |
| `20100db` | Split aggregate model and support modules | No behavioral change |
| `5a73adb` | Depend on published crates | Install section |
| `0e24a2f` | Rename the provider to one PascalCase word | `JeruknipisServiceProvider` |

Two commits are not in the list because they do not change the crate API: `9791a89` (README
installation text) and `ea421a7` (initial scaffold cleanup).

## Drift

| ID | Observation | Effect | Anchor |
| --- | --- | --- | --- |
| D-001 | `CashCount` and `jeruknipis_cash_counts` have no service method | Consumers must write and read the model directly | `src/services/outlets/close_shift.rs:18-44` |
| D-002 | Changelog stops at `0.1.0` | Do not infer `0.1.1` features from it | `CHANGELOG.md:7-16` |
| D-003 | `CashMovementKind::Float` is never written by a service | The opening float lives on the shift row | `src/models/cash_movement.rs:18-19` |
| D-004 | A reference longer than 255 bytes returns `InvalidKey` | The variant names a key, not a reference | `src/support/normalize_reference.rs:15-19` |
| D-005 | The staff lookup ignores `Contact.active` | An inactive staff contact can open a shift | `src/services/outlets/open_shift.rs:42-49` |
| D-006 | Duplicate pre-checks run without a lock | A race surfaces as `Database` | `src/services/outlets/open_register.rs:23-30` |
| D-007 | `open_shift` reads the outlet without a lock | A concurrent deactivation can pass | `src/services/outlets/open_shift.rs:22-36` |
| D-008 | `close_shift` recomputes expected cash from movements | A row outside `record_cash` changes the result | `src/services/outlets/close_shift.rs:34-44` |
| D-009 | Tax and service rates are checked separately | Their sum can exceed 10,000 bps | `src/support/rate.rs:3-9` |
| D-010 | The timezone is not checked against IANA | An unknown zone is stored | `src/support/normalize_timezone.rs:5-15` |
| D-011 | The currency exponent is discarded | Only the code is stored | `src/support/normalize_currency.rs:5-12` |
| D-012 | No update method for outlet details | Name, timezone, currency, rates are create-only | `src/services/outlets/create.rs:14-37` |
| D-013 | Event dispatch follows the commit | A listener error leaves a closed shift | `src/services/outlets/close_shift.rs:67-76` |
| D-014 | `build.rs` watches `tests/database/migrations` | The path is absent; the watch is a no-op | `build.rs:1-7` |

These are behavior notes at `2d1453c`. They are not part of a documentation change. Re-check them
after a version bump.

## Upgrade checklist

- [ ] Pin `laravel-rust` 0.3.0 and one driver feature.
- [ ] Pin `salakbali-laravel` 0.1 and `dukupalembang-laravel` 0.1.
- [ ] Register `SalakbaliServiceProvider` before `JeruknipisServiceProvider`.
- [ ] Run migrations and confirm the five tables.
- [ ] Create at least one `ContactKind::Staff` contact before the first shift.
- [ ] Check unfinished orders before `close_shift`; the package does not.
- [ ] Add an idempotency guard around `record_cash`.
- [ ] Treat `ShiftClosed` on a close retry as already closed.
- [ ] Enforce movement sign per kind in the caller.
- [ ] Run the suite for the chosen driver.

## Sources

- `Cargo.toml:1-66`, `Cargo.lock:807-810`, `Cargo.lock:1706-1709`,
  `Cargo.lock:3126-3129`, `Cargo.lock:3193-3196`, `Cargo.lock:3522-3525`
- `.github/workflows/ci.yml:1-164`
- `CHANGELOG.md:1-16`
- `src/services/outlets/open_shift.rs:17-85`,
  `src/support/normalize_currency.rs:5-12`, `src/support/rate.rs:3-9`,
  `src/support/normalize_timezone.rs:5-15`
- `git log --oneline`, `git show --stat 13e5bc8`
