# Evidence

This file records what the documentation for `jeruknipis-laravel` `0.1.1` covers, the source
anchor behind each material claim, the probes that were run, and the decisions taken while
writing. Package commit `2d1453c`, no git tag, analyzed `2026-12-14`.

## 1. Coverage ledger

| Deliverable | Lines | Covers | Primary sources |
| --- | --- | --- | --- |
| `README.md` | 329 | Scope, install, quick start, cash flow, lifecycle, value rules, API, integration, errors, drift, tests | `src/lib.rs`, `src/provider.rs`, `src/services/outlets/*`, migration, `tests/*` |
| `docs/introduction.md` | 128 | Model, boundaries, money rules, shift flow, reading path | `src/services/outlets/mod.rs`, `src/models/*`, `src/support/*` |
| `docs/installation.md` | 173 | Requirements, dependencies, providers, migrations, connection, verification | `Cargo.toml`, `src/provider.rs`, `tests/common/mod.rs`, CI |
| `docs/usage.md` | 420 | Every operation, a complete day, typed IDs, consumer columns | `src/services/outlets/*`, `src/integration.rs`, `tests/outlets.rs` |
| `docs/architecture.md` | 334 | Crate map, five tables, write paths, locks, event, error boundary | `src/models/*`, migration, `src/error.rs`, `src/events.rs` |
| `docs/errors.md` | 187 | 18 variants, nested errors, retry matrix, common mistakes | `src/error.rs`, `src/support/*`, service paths |
| `docs/compatibility.md` | 152 | Versions, features, database support, CI, sibling APIs, drift D-001 to D-014 | `Cargo.toml`, `Cargo.lock`, CI, `CHANGELOG.md`, git log |
| `.opencode/skills/jeruknipis-laravel/SKILL.md` | 161 | Agent scope, fast path, rules, footguns, file map, verification | All of the above |
| `references/api.md` | 401 | Models, inputs, methods, integration surface, event, provider | `src/models/*`, `src/support/types/*`, `src/services/outlets/*` |
| `references/recipes.md` | 349 | 20 task recipes from create to close and recovery | Service paths, `tests/*` |
| `references/errors-and-pitfalls.md` | 308 | Contract, recovery, retry, P-001 to P-015 | `src/error.rs`, `src/support/*`, service paths |
| `references/internals.md` | 348 | Module layout, schema, transaction bodies, locks, boundaries | `src/*`, migration, `tests/*` |
| `references/compatibility.md` | 149 | Versions, features, CI, sibling APIs, drift, upgrade list | `Cargo.toml`, `Cargo.lock`, CI, git log |
| `references/evidence.md` | this file | Coverage, anchors, drift, probes, decisions | This pass |

The package root has no AGENTS.md and no AGENT.md (`ls` returns "No such file or directory").
The package has no local rule file to read. Its `README.md`, `docs/`, and source were read
directly. This absence is recorded rather than filled; adding a rule file is not part of the
documentation task.

## 2. Evidence table

| ID | Claim | Anchor | Checked by |
| --- | --- | --- | --- |
| E-01 | Package version is `0.1.1`, edition 2024, MSRV 1.99 | `Cargo.toml:1-5` | `cat -n Cargo.toml` |
| E-02 | Dependencies are `laravel-rust` 0.3.0, `salakbali` 0.1.0, `dukupalembang` 0.1.0, `serde` 1, `thiserror` 2 | `Cargo.toml:41-46` | `cat -n Cargo.toml` |
| E-03 | Driver features `sqlite`, `postgres`, `mysql` only forward to `laravel-rust` | `Cargo.toml:48-56` | `cat -n Cargo.toml` |
| E-04 | Provider adds migrations and calls `discover` | `src/provider.rs:4-14` | `cat -n` |
| E-05 | Migration creates five tables | `database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92` | `cat -n` |
| E-06 | Outlet keys are varchar(191) and globally unique | migration `:5-17` | `cat -n` |
| E-07 | Register keys are unique per outlet | migration `:19-33` | `cat -n` |
| E-08 | Shift `staff_contact_id` has no foreign key | migration `:35-59` | `cat -n` |
| E-09 | The shift index on `(register_id, status)` is not unique | migration `:35-59` | `cat -n` |
| E-10 | `CashCount` table and model exist | migration `:61-75`, `src/models/cash_count.rs:9-44` | `cat -n` |
| E-11 | No service method reads or writes `CashCount` | `rg 'CashCount' src/services` returns nothing | `rg` |
| E-12 | Keys are trimmed, 1 to 150 bytes, no whitespace | `src/support/normalize_key.rs:3-13` | `cat -n` |
| E-13 | Names are trimmed, 1 to 255 bytes | `src/support/normalize_name.rs:3-13` | `cat -n` |
| E-14 | Timezones are trimmed, 1 to 64 bytes, no whitespace, no IANA check | `src/support/normalize_timezone.rs:3-15` | `cat -n` |
| E-15 | Currency is validated by `Currency::new(trim, 0)` and only the code is stored | `src/support/normalize_currency.rs:5-12` | `cat -n` |
| E-16 | Rates are `0..=10000` basis points, checked separately | `src/support/rate.rs:3-9` | `cat -n` |
| E-17 | Opening float and counted cash allow zero; movement amount rejects zero | `src/support/cash.rs:3-9`, `src/support/amount.rs:3-9` | `cat -n` |
| E-18 | A long reference returns `InvalidKey` | `src/support/normalize_reference.rs:15-19` | `cat -n` |
| E-19 | `create` checks the global key before insert | `src/services/outlets/create.rs:14-37` | `cat -n` |
| E-20 | `open_register` rejects an inactive outlet and checks `(outlet_id, key)` | `src/services/outlets/open_register.rs:13-40` | `cat -n` |
| E-21 | `open_shift` locks the register, checks outlet match, active flags, staff kind, key, open shift | `src/services/outlets/open_shift.rs:17-85` | `cat -n` |
| E-22 | Staff lookup is `Contacts::find_by_id(ContactId)` and checks `ContactKind::Staff` only | `src/services/outlets/open_shift.rs:42-49` | `cat -n` |
| E-23 | `record_cash` locks the shift, rejects closed, inserts, increments expected cash in SQL | `src/services/outlets/record_cash.rs:16-43` | `cat -n` |
| E-24 | `close_shift` recomputes expected from the float and movements with checked arithmetic | `src/services/outlets/close_shift.rs:34-44` | `cat -n` |
| E-25 | `ShiftClosed` is dispatched after the transaction callback returns | `src/services/outlets/close_shift.rs:67-76` | `cat -n` |
| E-26 | `unpack` restores a typed error or wraps the framework error as `Database` | `src/error.rs:96-102` | `cat -n` |
| E-27 | `JerukError` has 18 variants | `src/error.rs:6-88` | `cat -n`, counted manually |
| E-28 | Typed IDs, traits, and column helpers are at the stated lines | `src/integration.rs:5-136` | `cat -n` |
| E-29 | Batch loaders return early on an empty slice and order by ID | `src/services/outlets/integration.rs:47-90` | `cat -n` |
| E-30 | The test suite has 11 outlet tests and 2 integration tests | `tests/outlets.rs`, `tests/integration.rs` | `cargo test` output |
| E-31 | One doctest compiles | `src/lib.rs:8-17` | `cargo test --doc` output |
| E-32 | Test harness registers Salakbali before Jeruknipis | `tests/common/mod.rs:6-13` | `cat -n` |
| E-33 | Test harness uses SQLite memory unless `TEST_DATABASE_URL` is set | `tests/common/mod.rs:15-28` | `cat -n` |
| E-34 | CI runs SQLite, PostgreSQL 18, MySQL 8.4, playground, MSRV 1.99.0, package | `.github/workflows/ci.yml:19-164` | `cat -n` |
| E-35 | Changelog stops at `0.1.0` | `CHANGELOG.md:7-16` | `cat -n` |
| E-36 | No git tag exists | `git tag` | empty output |
| E-37 | Release commit `13e5bc8` changes only `Cargo.toml` | `git show --stat 13e5bc8` | 1 file changed |
| E-38 | Locked versions match the manifest | `Cargo.lock:807-810`, `:1706-1709`, `:3126-3129`, `:3193-3196`, `:3522-3525` | `grep -n -A3` |
| E-39 | `justfile` runs the playground with `cargo run -p playground -- migrate` | `justfile:53-54` | `cat -n` |
| E-40 | `build.rs` watches `tests/database/migrations`, which does not exist | `build.rs:1-7` | `cat -n`, `ls tests` |

## 3. Drift table

| ID | Observation | Why it matters | Anchor | Status |
| --- | --- | --- | --- | --- |
| D-001 | `CashCount` and its table have no service method | A close does not use denomination counts | `src/services/outlets/close_shift.rs:18-44` | Open at `2d1453c` |
| D-002 | Changelog stops at `0.1.0` | The changelog under-reports `0.1.1` | `CHANGELOG.md:7-16` | Open |
| D-003 | `CashMovementKind::Float` is never written by a service | The opening float lives on the shift row | `src/models/cash_movement.rs:18-19` | Open |
| D-004 | A long reference returns `InvalidKey` | The variant name misleads callers | `src/support/normalize_reference.rs:15-19` | Open |
| D-005 | The staff lookup ignores `Contact.active` | An inactive staff contact can open a shift | `src/services/outlets/open_shift.rs:42-49` | Open |
| D-006 | Duplicate pre-checks run without a lock | A race surfaces as `Database`, not `DuplicateKey` | `src/services/outlets/open_register.rs:23-30` | Open |
| D-007 | `open_shift` reads the outlet without a lock | A concurrent deactivation can pass the check | `src/services/outlets/open_shift.rs:22-36` | Open |
| D-008 | `close_shift` recomputes from movements | A row written outside `record_cash` changes the close | `src/services/outlets/close_shift.rs:34-44` | Open |
| D-009 | Tax and service rates are checked separately | Their sum can exceed 100 percent | `src/support/rate.rs:3-9` | Open |
| D-010 | The timezone is not checked against IANA | An unknown zone is stored | `src/support/normalize_timezone.rs:5-15` | Open |
| D-011 | The currency exponent is discarded | Only the code is stored | `src/support/normalize_currency.rs:5-12` | Open |
| D-012 | No update method for outlet details | Name, timezone, currency, and rates are create-only | `src/services/outlets/create.rs:14-37` | Open |
| D-013 | Event dispatch follows the commit | A listener error leaves a closed shift | `src/services/outlets/close_shift.rs:67-76` | Open |
| D-014 | `build.rs` watches an absent migration path | The second watch is a no-op | `build.rs:1-7` | Open |

These are documented, not fixed. The task was documentation and a usage skill. Changing the
source, tests, or migration is out of scope and was not done.

## 4. Probe log

Working directory: `/root/project/jeruknipis-laravel-rust`, branch
`docs/package-readme-and-docs`, base commit `2d1453c`.

### Source and test probes

| Command | Result |
| --- | --- |
| `cargo test -p jeruknipis-laravel --all-targets --features sqlite` | Exit 0. 0 lib tests, 2 integration tests, 11 outlet tests passed |
| `cargo test -p jeruknipis-laravel --doc --features sqlite` | Exit 0. 1 doctest passed |
| `cargo fmt --all -- --check` | Exit 0 |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 |

PostgreSQL and MySQL were not run locally. No server was started, and `TEST_DATABASE_URL` was not
set. The compatibility page states that CI covers those drivers.

### Documentation probes

| Command | Result |
| --- | --- |
| `bash /tmp/opencode/jeruknipis-anchor-probe.sh` | Final run: no missing markdown links, no missing backtick file, no out-of-range anchor |
| `npx --yes markdownlint-cli2@0.23.2 --config /root/project/manifesting/.markdownlint-cli2.yaml --no-globs 'README.md' 'docs/*.md' '.opencode/skills/**/*.md'` | 14 files linted, 0 issues |
| `git status --short` | `README.md`, `docs/installation.md`, `docs/introduction.md` modified; `.opencode/`, `docs/architecture.md`, `docs/compatibility.md`, `docs/errors.md`, `docs/usage.md` untracked |

The anchor probe extracts every markdown link and every backticked path with an optional line
range. It resolves skill-relative `references/...` citations, checks that the file exists, and
checks the line range against the file length. The first run found:

- four citations of the timezone normalizer ending at line 16 in a 15-line file;
- shorthand service citations such as the register service with a line range that did not resolve
  from the repository root;
- the not-yet-written `references/evidence.md`.

The citations were expanded to full paths and the timezone ranges corrected to `3-15`. The probe
was rerun after this file was written.

The markdownlint command uses `--no-globs` so the manifesting config does not pull in generated
`target/doc` files. The linted set is exactly the 14 authored files.

### Consumer-facing checks named in the docs

The skill instructs the reader to assert four values after a first integration: shift status is
`Open`, `expected_cash` equals the opening float, a movement changes `expected_cash`, and the
close difference equals counted minus expected. Those four values appear in
`tests/outlets.rs:39-109` and were confirmed by the passing suite.

## 5. Decision log

| Decision | Alternative rejected | Reason |
| --- | --- | --- |
| Write all deliverables in English | Keep the existing Indonesian pages and translate later | The task requires English docs and skill text |
| Put the skill at `.opencode/skills/jeruknipis-laravel/` | A repository-level skill folder | The skill travels with the package, next to the docs it cites |
| Keep six `docs/` pages plus a six-file skill reference set | One large reference file | The house style separates API, recipes, errors, internals, compatibility, and evidence |
| Record drift as D-001 to D-014 | Fix the source findings | Source, tests, migration, and manifests are out of scope for this task |
| State SQLite-only local probes | Claim all databases were tested | No PostgreSQL or MySQL server was run locally |
| Treat `CHANGELOG.md` as stale and cite git commits | Infer `0.1.1` changes from the changelog | The changelog ends at `0.1.0`; the release commit changes only `Cargo.toml` |
| Describe `CashCount` as unused | Describe it as part of the close flow | No service method reads or writes it, and `close_shift` takes the total directly |
| Record the absence of AGENTS.md/AGENT.md | Create a rule file | The task is documentation, not package governance |
| Anchor every material claim to a file and line | Summarize from memory | The repository rules require evidence-anchored authoring |
| Use full paths in the skill source lists | Shorten repeated paths | Bare file names do not resolve from the repository root and fail the anchor probe |

## 6. Scope boundary

Touched files:

- `README.md` (rewritten)
- `docs/introduction.md` (rewritten)
- `docs/installation.md` (rewritten)
- `docs/usage.md` (new)
- `docs/architecture.md` (new)
- `docs/errors.md` (new)
- `docs/compatibility.md` (new)
- `.opencode/skills/jeruknipis-laravel/SKILL.md` (new)
- `.opencode/skills/jeruknipis-laravel/references/api.md` (new)
- `.opencode/skills/jeruknipis-laravel/references/recipes.md` (new)
- `.opencode/skills/jeruknipis-laravel/references/errors-and-pitfalls.md` (new)
- `.opencode/skills/jeruknipis-laravel/references/internals.md` (new)
- `.opencode/skills/jeruknipis-laravel/references/compatibility.md` (new)
- `.opencode/skills/jeruknipis-laravel/references/evidence.md` (new)

Not touched: `src/`, `tests/`, `database/`, `Cargo.toml`, `Cargo.lock`, `justfile`,
`.github/`, `playground/`, `CHANGELOG.md`, and any package gate.

No commit or push was made. The changes are left in the working tree on
`docs/package-readme-and-docs` for review.

## Sources

- `Cargo.toml:1-66`, `Cargo.lock` entries named above
- `src/lib.rs:1-36`, `src/provider.rs:1-15`, `src/error.rs:1-103`,
  `src/events.rs:1-12`, `src/integration.rs:1-136`
- `src/models/*.rs`, `src/support/*.rs`, `src/support/types/*.rs`
- `src/services/outlets/*.rs`
- `database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`
- `tests/outlets.rs:1-294`, `tests/integration.rs:1-90`, `tests/common/mod.rs:1-34`
- `.github/workflows/ci.yml:1-164`, `justfile:1-76`, `CHANGELOG.md:1-16`, `build.rs:1-7`
