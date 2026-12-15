# Introduction

`jeruknipis-laravel` gives a Laravel for Rust application outlets, cash registers, staffed
shifts, and a cash reconciliation at closing. It stores money as integer minor units, for
example rupiah with no decimals or cents as one hundredth of a unit. It does not process
orders, payments, product prices, or staff schedules.

Package `jeruknipis-laravel` `0.1.8` (commit `2d1453c`, no tag), Rust `1.99`, analyzed
`2026-12-14`.

## Who this is for

The package serves an application that already has staff contacts and needs to answer four
questions:

- Which outlet and which drawer did this cash belong to?
- Who was on shift, and when did the shift start and end?
- What cash should be in the drawer when the shift closes?
- What was counted, and how large is the difference?

The reader is expected to know the `laravel-rust` application builder, service providers, and
migrations. The package does not teach the framework.

## Three documents

- **README** is the front page: scope, install, quick start, rules, and links.
- **docs/usage.md** is the task guide: one section per operation, plus a complete day.
- **the skill** in `.opencode/skills/jeruknipis-laravel/` is the agent reference: exact
  signatures, footguns, internals, and the evidence ledger.

This page explains the model. It is the shortest path to deciding whether the package fits.

## What the package does not do

- It does not create orders, order lines, or payments.
- It does not calculate tax or service charges. It stores default rates in basis points for the
  consumer to read.
- It does not validate a timezone against the IANA database. It trims the string and checks its
  length.
- It does not write cash denomination counts. `CashCount` is exported, but no service method
  creates or reads a row.
- It does not enforce a sign per cash movement kind. The caller decides whether a `Refund` is
  stored as a negative amount.
- It does not check whether an order is still open before a shift closes. That check belongs to
  the consumer.
- It does not update an outlet name, timezone, currency, or rate after creation. It only flips
  the active flag.
- It does not reopen a closed shift.

## The service

`Outlets` is a zero-size service. Construct it once with `Outlets::new()` and reuse the value;
every method takes `&self` ([`src/services/outlets/mod.rs:16-25`](../src/services/outlets/mod.rs#L16-L25)).

The methods split into four groups:

| Group | Methods | Effect |
| --- | --- | --- |
| Setup | `create`, `open_register` | Create an outlet and a drawer |
| Shift | `open_shift`, `record_cash`, `close_shift` | Run one staffed period |
| Activation | `set_outlet_active`, `set_register_active` | Stop new business without deleting history |
| Reads | `find_outlet`, `registers`, `find_register`, `find_shift`, `cash_movements` | Read stored rows |

The integration surface adds typed IDs, consumer traits, column helpers, and batch loaders. It
is documented in [usage.md](usage.md#typed-ids-and-consumer-helpers).

## Provider

`JeruknipisServiceProvider` embeds the migration directory and calls `discover`
([`src/provider.rs:4-14`](../src/provider.rs#L4-L14)). Register it after
`SalakbaliServiceProvider`, because `open_shift` looks up staff contacts through
`salakbali-laravel` at runtime ([`src/services/outlets/open_shift.rs:42-49`](../src/services/outlets/open_shift.rs#L42-L49)).

## Money

Every amount is an `i64` in the smallest unit of the outlet currency. The package never uses a
floating point number. The outlet stores only the currency code; the exponent is not stored
([`src/support/normalize_currency.rs:5-12`](../src/support/normalize_currency.rs#L5-L12)).

The opening float may be zero. The counted cash may be zero. A movement amount may not be zero,
but it may be positive or negative ([`src/support/amount.rs:3-9`](../src/support/amount.rs#L3-L9),
[`src/support/cash.rs:3-9`](../src/support/cash.rs#L3-L9)).

## Shift flow

1. Create an outlet with a timezone, currency, and default rates.
2. Open a register inside the outlet.
3. Create or find a contact with `ContactKind::Staff`.
4. Open a shift with a globally unique key, a positive or zero opening float, and the staff
   contact.
5. Record signed cash movements while the shift is open.
6. Close the shift with the counted cash. The package stores the expected cash, the counted
   cash, the difference, and the closing time.

```text
outlet
  └── register
        └── shift (open)
              ├── cash movement
              ├── cash movement
              └── shift (closed) -> expected, counted, difference
```

The one-open-shift rule is enforced under a register row lock, not a unique index. Two callers
cannot both open a shift on the same register
([`src/services/outlets/open_shift.rs:21-62`](../src/services/outlets/open_shift.rs#L21-L62)).

## Where to go next

- First install: [installation.md](installation.md).
- First working call: [usage.md](usage.md#create-an-outlet).
- Daily operations: [usage.md](usage.md#a-complete-day).
- Failure handling: [errors.md](errors.md).
- Design and concurrency: [architecture.md](architecture.md).
- Versions and known drift: [compatibility.md](compatibility.md).

## Sources

- `src/lib.rs:1-36`
- `src/services/outlets/mod.rs:16-51`
- `src/provider.rs:4-14`
- `src/services/outlets/open_shift.rs:17-85`
- `src/services/outlets/close_shift.rs:18-77`
- `src/models/shift.rs:5-58`
- `src/models/cash_count.rs:9-44`
- `src/support/normalize_currency.rs:5-12`, `src/support/amount.rs:3-9`,
  `src/support/cash.rs:3-9`
- `database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:1-92`
