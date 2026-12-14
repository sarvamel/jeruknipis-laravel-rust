# Installation

This page installs `jeruknipis-laravel` `0.1.1` in a Laravel for Rust `0.3.0` application and
proves the integration with a migration and a test run.

## Requirements

| Requirement | Value |
| --- | --- |
| Rust | 1.99 or newer, edition 2024 |
| Framework | `laravel-rust` 0.3.0 |
| Package | `jeruknipis-laravel` 0.1.1 |
| Database | SQLite, PostgreSQL, or MySQL |
| Peer packages | `salakbali-laravel` 0.1.0, `dukupalembang-laravel` 0.1.0 |

The manifest declares `edition = "2024"` and `rust-version = "1.99"`
([`Cargo.toml:1-5`](../Cargo.toml#L1-L5)). CI also runs a dedicated MSRV job on Rust 1.99.0
([`.github/workflows/ci.yml:137-153`](../.github/workflows/ci.yml#L137-L153)).

## Dependencies

```toml
[dependencies]
jeruknipis-laravel = "0.1"
salakbali-laravel = "0.1"
dukupalembang-laravel = "0.1"
laravel-rust = { version = "0.3.0", features = ["database-postgres"] }
```

- `salakbali-laravel` supplies the staff contact that `open_shift` requires.
- `dukupalembang-laravel` supplies the `Currency` validator behind `InvalidCurrency`.
- `laravel-rust` supplies the database driver. The package declares `sqlite`, `postgres`, and
  `mysql` features only so it can build on its own
  ([`Cargo.toml:41-56`](../Cargo.toml#L41-L56)).

Use one driver feature in the application. Do not enable several unless the application really
switches connections at runtime.

## Providers

Register Salakbali first, then Jeruknipis.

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

The order matches the test harness at [`tests/common/mod.rs:6-13`](../tests/common/mod.rs#L6-L13).
`open_shift` performs a real contact lookup:

```rust
let contact = Contacts::new()
    .find_by_id(ContactId::new(input.staff_contact_id))
    .await?
    .ok_or(JerukError::StaffNotFound(input.staff_contact_id))?;

if contact.kind != ContactKind::Staff {
    return Err(JerukError::NotStaff(contact.id).into());
}
```

Source: [`src/services/outlets/open_shift.rs:42-49`](../src/services/outlets/open_shift.rs#L42-L49).
If the Salakbali provider is missing, that lookup fails at runtime.

## Migrations

`JeruknipisServiceProvider::register` adds the embedded migration directory and calls `discover`
([`src/provider.rs:4-14`](../src/provider.rs#L4-L14)). Run the application migration command after the provider is registered. The
playground in this repository runs its own binary:

```sh
cargo run -p playground -- migrate
```

Source: [`justfile:53-54`](../justfile#L53-L54). The `laravel-rust` console
kernel provides the `migrate` command; the application chooses how it is
invoked.

The migration creates five tables
([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L1-L92)):

| Table | Purpose |
| --- | --- |
| `jeruknipis_outlets` | Outlet identity, timezone, currency, default rates, active flag |
| `jeruknipis_registers` | Drawer key and name, unique per outlet, active flag |
| `jeruknipis_shifts` | Staffed period, float, expected cash, counted cash, difference |
| `jeruknipis_cash_counts` | Denomination counts; exported model, no service writes it |
| `jeruknipis_cash_movements` | Signed cash changes on a shift |

The package does not run migrations itself. The application owns the migration command and the
database connection.

## Database configuration

The application chooses the connection. The test harness uses `DB_CONNECTION` and
`DATABASE_URL` and falls back to SQLite in memory
([`tests/common/mod.rs:15-28`](../tests/common/mod.rs#L15-L28)):

| Variable | Example | Meaning |
| --- | --- | --- |
| `DB_CONNECTION` | `postgres` | Driver name |
| `DATABASE_URL` | `postgres://user:pass@host/db` | Connection string |

The package schema uses no database-specific SQL beyond the framework's schema builder. CI runs
the same suite on SQLite, PostgreSQL 18, and MySQL 8.4
([`.github/workflows/ci.yml:19-120`](../.github/workflows/ci.yml#L19-L120)).

## Verify the installation

Run the package suite against SQLite:

```sh
cargo test -p jeruknipis-laravel --all-targets --features sqlite
cargo test -p jeruknipis-laravel --doc --features sqlite
```

Observed at `2d1453c` on 2026-12-14: 11 outlet tests, 2 integration tests, and 1 doctest pass.

For a smaller proof in the application, create an outlet and assert the stored row:

```rust
use jeruknipis_laravel::{NewOutlet, Outlets};

let outlet = Outlets::new()
    .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR"))
    .await?;

assert_eq!(outlet.currency, "IDR");
assert!(outlet.active);
```

## Checklist

- [ ] `Cargo.toml` pins `laravel-rust` 0.3.0 and one driver feature.
- [ ] `salakbali-laravel` and `dukupalembang-laravel` are direct dependencies.
- [ ] `SalakbaliServiceProvider` is registered before `JeruknipisServiceProvider`.
- [ ] The application migration command includes the package migration directory.
- [ ] The five tables exist in the target database.
- [ ] A staff contact exists before the first `open_shift`.
- [ ] The package tests pass against the chosen driver.

## If it fails

| Symptom | Cause | Fix |
| --- | --- | --- |
| `StaffNotFound` on `open_shift` | No contact has the ID, or the Salakbali provider is missing | Create the contact; register Salakbali first |
| `NotStaff` on `open_shift` | The contact exists but is a customer or supplier | Use a `ContactKind::Staff` contact |
| `Database` during `open_shift` | The contact lookup failed | Check the Salakbali tables and connection |
| `Table not found` during `create` | Migrations did not run | Run the application migration command |
| `InvalidCurrency` on `create` | The code is not three ASCII uppercase letters | Use a code such as `IDR` or `USD` |
| `InvalidRate` on `create` | A rate is outside `0..=10000` | Store basis points, for example 1100 for 11 percent |

## Next

Continue with [usage.md](usage.md#create-an-outlet) for the first shift and a complete day.

## Sources

- `Cargo.toml:1-66`
- `src/provider.rs:4-14`
- `src/services/outlets/open_shift.rs:17-85`
- `database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`
- `tests/common/mod.rs:6-34`
- `.github/workflows/ci.yml:19-164`
- `justfile:49-54`
