# Errors and pitfalls

Every package operation returns `JerukResult<T>`, which is `Result<T, JerukError>`. The enum is
[`src/error.rs:6-88`](../../../../src/error.rs#L6-L88). This page gives the contract, the
recovery for each variant, the retry matrix, and the pitfalls that cost time.

## Error contract

| Variant | Fields | Message shape | Raised by |
| --- | --- | --- | --- |
| `InvalidKey` | `key: String` | `` invalid key `{key}` `` | `create`, `open_register`, `open_shift`, and a long reference |
| `InvalidName` | `name: String` | `` invalid name `{name}` `` | `create`, `open_register` |
| `InvalidTimezone` | `timezone: String` | `` invalid timezone `{timezone}` `` | `create` |
| `InvalidRate` | `rate: i64` | `invalid rate {rate} basis points` | `create` |
| `InvalidAmount` | `i64` (tuple) | `invalid cash amount {0}` | `open_shift`, `record_cash`, `close_shift` |
| `DuplicateKey` | `key: String` | `` key `{key}` already exists `` | `create`, `open_register`, `open_shift` |
| `OutletNotFound` | `i64` (tuple) | `outlet {0} does not exist` | `open_register`, `open_shift`, `set_outlet_active` |
| `RegisterNotFound` | `i64` (tuple) | `register {0} does not exist` | `open_shift`, `set_register_active` |
| `OutletInactive` | `i64` (tuple) | `outlet {0} is inactive` | `open_register`, `open_shift` |
| `RegisterInactive` | `i64` (tuple) | `register {0} is inactive` | `open_shift` |
| `RegisterOutletMismatch` | `register`, `expected`, `actual` | `register {register} belongs to outlet {actual}, not outlet {expected}` | `open_shift` |
| `ShiftNotFound` | `i64` (tuple) | `shift {0} does not exist` | `record_cash`, `close_shift` |
| `ShiftAlreadyOpen` | `i64` (tuple) | `register {0} already has an open shift` | `open_shift` |
| `ShiftClosed` | `i64` (tuple) | `shift {0} is closed` | `record_cash`, `close_shift` |
| `StaffNotFound` | `i64` (tuple) | `staff contact {0} does not exist` | `open_shift` |
| `NotStaff` | `i64` (tuple) | `contact {0} is not staff` | `open_shift` |
| `InvalidCurrency` | `currency`, `reason` | `` invalid currency `{currency}`: {reason} `` | `create` |
| `Database` | `laravel::Error` | `the outlet store failed: {0}` | Any query, lookup, or dispatch |

The message text is for logs. Match the variant and its fields. Wording can change without a
semver break.

## Where each variant comes from

### Input shape

- `InvalidKey` comes from `normalize_key`:
  [`src/support/normalize_key.rs:5-13`](../../../../src/support/normalize_key.rs#L5-L13). Empty,
  longer than 150 bytes, or containing whitespace fails.
- `InvalidName` comes from `normalize_name`:
  [`src/support/normalize_name.rs:5-13`](../../../../src/support/normalize_name.rs#L5-L13). Empty
  or longer than 255 bytes fails.
- `InvalidTimezone` comes from `normalize_timezone`:
  [`src/support/normalize_timezone.rs:5-15`](../../../../src/support/normalize_timezone.rs#L5-L15).
  Empty, longer than 64 bytes, or containing whitespace fails. There is no IANA lookup.
- `InvalidRate` comes from `rate`:
  [`src/support/rate.rs:3-9`](../../../../src/support/rate.rs#L3-L9). Outside `0..=10000` fails.
- `InvalidAmount` comes from `amount`, `cash`, or a checked sum:
  [`src/support/amount.rs:3-9`](../../../../src/support/amount.rs#L3-L9),
  [`src/support/cash.rs:3-9`](../../../../src/support/cash.rs#L3-L9),
  [`src/services/outlets/close_shift.rs:34-44`](../../../../src/services/outlets/close_shift.rs#L34-L44).
  Zero movement, negative float or counted cash, and overflow share the variant.
- `InvalidCurrency` comes from `normalize_currency`:
  [`src/support/normalize_currency.rs:5-12`](../../../../src/support/normalize_currency.rs#L5-L12).
  The `DukuError` is mapped before the transaction, so it stays typed.

### State and rows

- `OutletNotFound`, `RegisterNotFound`, and `ShiftNotFound` come from the shared loaders in
  [`src/services/outlets/mod.rs:27-51`](../../../../src/services/outlets/mod.rs#L27-L51).
- `OutletInactive` and `RegisterInactive` are checked in
  [`src/services/outlets/open_register.rs:16-18`](../../../../src/services/outlets/open_register.rs#L16-L18)
  and
  [`src/services/outlets/open_shift.rs:34-40`](../../../../src/services/outlets/open_shift.rs#L34-L40).
- `RegisterOutletMismatch` is checked before the active flags:
  [`src/services/outlets/open_shift.rs:25-32`](../../../../src/services/outlets/open_shift.rs#L25-L32).
- `ShiftAlreadyOpen` is checked under the register lock:
  [`src/services/outlets/open_shift.rs:55-62`](../../../../src/services/outlets/open_shift.rs#L55-L62).
- `ShiftClosed` is the only state error for a closed shift:
  [`src/services/outlets/record_cash.rs:23-25`](../../../../src/services/outlets/record_cash.rs#L23-L25),
  [`src/services/outlets/close_shift.rs:24-26`](../../../../src/services/outlets/close_shift.rs#L24-L26).
- `StaffNotFound` and `NotStaff` come from the Salakbali lookup:
  [`src/services/outlets/open_shift.rs:42-49`](../../../../src/services/outlets/open_shift.rs#L42-L49).

### Storage

`Database` wraps `laravel::Error` through the blanket conversion in
[`src/error.rs:90-94`](../../../../src/error.rs#L90-L94). The transaction closures return
`laravel::Result<T>`, and `unpack` restores a `JerukError` raised inside them
([`src/error.rs:96-102`](../../../../src/error.rs#L96-L102)):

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

Anything else becomes `Database`, including:

- a SQL or connection error;
- a `SalakError` from the staff lookup;
- a listener error from `ShiftClosed`.

To inspect the cause, walk the `laravel::Error` chain. Do not expect a Salakbali variant to
surface; the package does not re-export one.

## Recovery table

| Error | Committed? | Retry? | Recovery |
| --- | --- | --- | --- |
| `InvalidKey` | No | No | Trim and shorten the key; remove whitespace |
| `InvalidName` | No | No | Trim and shorten the name to 255 bytes |
| `InvalidTimezone` | No | No | Use a zone string without spaces, at most 64 bytes |
| `InvalidRate` | No | No | Pass basis points in `0..=10000` |
| `InvalidAmount` | No | No | Fix the zero amount, negative cash, or overflow |
| `InvalidCurrency` | No | No | Pass three ASCII uppercase letters |
| `DuplicateKey` | No | No | Load the existing row or choose a new key |
| `OutletNotFound` / `RegisterNotFound` / `ShiftNotFound` | No | No | Create or load the missing row |
| `OutletInactive` / `RegisterInactive` | No | No | Activate the row or choose another one |
| `RegisterOutletMismatch` | No | No | Pass the register's real outlet |
| `ShiftAlreadyOpen` | No | No | Find the open shift and reuse it |
| `StaffNotFound` | No | No | Create the contact, or fix the ID |
| `NotStaff` | No | No | Choose a `ContactKind::Staff` contact |
| `ShiftClosed` on `record_cash` | No | No | Stop; the shift is closed |
| `ShiftClosed` on `close_shift` | Yes, if the first close committed | Treat as closed | Read the shift, then stop |
| `Database` before commit | Unknown | Only for a transient cause | Re-read state first |
| `Database` from a listener after close | Yes | Close is durable | Repair the listener effect |

## Retry rules

### `record_cash` is not idempotent

The movement table has no business key
([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:77-91`](../../../../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L77-L91)).
A retry after an ambiguous timeout inserts a second movement and adds the amount twice. Before
retrying, read the shift and its movements:

```rust
let movements = outlets.cash_movements(shift.id).await?;
let already_recorded = movements.iter().any(|movement| {
    movement.reference.as_deref() == Some("order:1")
        && movement.kind == CashMovementKind::Sale
        && movement.amount == 50_000
});

if !already_recorded {
    outlets
        .record_cash(
            shift.id,
            NewCashMovement::new(CashMovementKind::Sale, 50_000).reference("order:1"),
        )
        .await?;
}
```

Use a consumer-side guard when more than one process can record the same business event.

### A retried `close_shift` returns `ShiftClosed`

The close commits before the event is dispatched
([`src/services/outlets/close_shift.rs:67-76`](../../../../src/services/outlets/close_shift.rs#L67-L76)).
If the first close succeeded and the listener failed, a retry returns `ShiftClosed`. Treat that
as already closed and repair the listener effect separately.

### A retried `open_shift` does not return the first shift

There is no idempotency key. A retry with the same key returns `DuplicateKey`; a retry with a new
key returns `ShiftAlreadyOpen` while the first shift is open. Query the open shift:

```rust
let open = Shift::query()
    .filter(Shift::register_id.eq(register.id))
    .filter(Shift::status.eq(ShiftStatus::Open))
    .first()
    .await?;
```

### `Database` needs a cause check

Do not retry `Database` blindly. It covers a duplicate that raced past a pre-check, a failing
contact lookup, and a listener error. Read the chain and the stored state first.

## Pitfalls

### P-001: Writing `CashCount` rows does not change the close

`CashCount` and `jeruknipis_cash_counts` exist, but no service writes or reads them. `close_shift`
uses its `counted_cash` argument
([`src/services/outlets/close_shift.rs:18-44`](../../../../src/services/outlets/close_shift.rs#L18-L44)).
If the application records denominations, sum them itself and pass the total.

### P-002: The movement kind does not set the sign

`record_cash` accepts a negative `Sale` or a positive `Refund`. The kind is a label
([`src/models/cash_movement.rs:9-33`](../../../../src/models/cash_movement.rs#L9-L33)). Validate
the sign in the caller.

### P-003: A long reference reports `InvalidKey`

There is no `InvalidReference`
([`src/support/normalize_reference.rs:15-19`](../../../../src/support/normalize_reference.rs#L15-L19)).
Inspect the `key` field, not the variant name, to learn what failed.

### P-004: An inactive staff contact can open a shift

The lookup checks the kind, not the `active` flag
([`src/services/outlets/open_shift.rs:42-49`](../../../../src/services/outlets/open_shift.rs#L42-L49)).
Check `contact.active` in the application if it matters.

### P-005: A duplicate race surfaces as `Database`

`create`, `open_register`, and `open_shift` pre-check duplicates without a lock
([`src/services/outlets/create.rs:22-24`](../../../../src/services/outlets/create.rs#L22-L24),
[`src/services/outlets/open_register.rs:23-30`](../../../../src/services/outlets/open_register.rs#L23-L30),
[`src/services/outlets/open_shift.rs:51-53`](../../../../src/services/outlets/open_shift.rs#L51-L53)).
The unique index is the final guard. A race returns `Database`, not `DuplicateKey`.

### P-006: `open_shift` reads the outlet without a lock

The outlet is loaded before the register lock and is never locked
([`src/services/outlets/open_shift.rs:22-36`](../../../../src/services/outlets/open_shift.rs#L22-L36)).
A concurrent deactivation can pass the active check. Serialize outlet deactivation in the
application if the window matters.

### P-007: `expected_cash` can drift from the movements

`record_cash` increments the stored column in SQL
([`src/services/outlets/record_cash.rs:36-36`](../../../../src/services/outlets/record_cash.rs#L36-L36)).
`close_shift` recomputes from rows. A movement written outside `record_cash` changes the close
result but not the stored column until the close overwrites it.

### P-008: `close_shift` does not check orders

The package does not depend on the order package
([`src/services/outlets/close_shift.rs:12-18`](../../../../src/services/outlets/close_shift.rs#L12-L18)).
The caller checks unfinished orders before closing.

### P-009: The outlet is create-only

There is no update method for name, timezone, currency, tax rate, or service charge
([`src/services/outlets/create.rs:14-37`](../../../../src/services/outlets/create.rs#L14-L37)).
Only `set_outlet_active` changes a stored outlet. Plan a create path for new values, or write the
model directly and accept the validation bypass.

### P-010: Tax and service rates are checked separately

Each rate is in `0..=10000`, but their sum can exceed 10,000 basis points
([`src/support/rate.rs:3-9`](../../../../src/support/rate.rs#L3-L9)). Enforce a combined cap in
the application if needed.

### P-011: The timezone is a string, not a calendar rule

An unknown zone is stored
([`src/support/normalize_timezone.rs:5-15`](../../../../src/support/normalize_timezone.rs#L5-L15)).
Validate against a timezone database in the application when reporting or scheduling depends on
it.

### P-012: The currency exponent is discarded

Only the three-letter code is stored
([`src/support/normalize_currency.rs:5-12`](../../../../src/support/normalize_currency.rs#L5-L12)).
The application decides how many minor units make one major unit.

### P-013: The changelog stops at `0.1.0`

The crate is `0.1.1`. Activation and the typed contact lookup landed after the changelog entry.
Treat the source as the contract.

### P-014: A listener failure follows a durable close

`ShiftClosed` is dispatched after the commit
([`src/services/outlets/close_shift.rs:67-76`](../../../../src/services/outlets/close_shift.rs#L67-L76)).
The error is real, but the close is not rolled back.

### P-015: `build.rs` watches an absent path

The second rerun path, `tests/database/migrations`, does not exist
([`build.rs:1-7`](../../../../build.rs#L1-L7)). Editing it has no effect. This is harmless, but do
not rely on it.

## Deciding what to log

Log the variant and the ID fields. The message text already includes the rejected value for most
input errors, but not the field names for tuple variants. A log line that includes
`std::mem::discriminant(&error)` and the extracted ID is enough to triage.

```rust
match &error {
    JerukError::ShiftClosed(id) | JerukError::ShiftNotFound(id) => {
        tracing::warn!(shift_id = id, "shift state error");
    }
    JerukError::Database(inner) => {
        tracing::error!(cause = %inner, "outlet store failed");
    }
    _ => {}
}
```

## Sources

- `src/error.rs:1-103`
- `src/support/normalize_key.rs:1-13`, `src/support/normalize_name.rs:1-13`,
  `src/support/normalize_timezone.rs:1-15`, `src/support/normalize_currency.rs:1-12`,
  `src/support/normalize_reference.rs:1-22`, `src/support/rate.rs:1-9`,
  `src/support/amount.rs:1-9`, `src/support/cash.rs:1-9`
- `src/services/outlets/create.rs:14-37`, `src/services/outlets/open_register.rs:13-40`,
  `src/services/outlets/open_shift.rs:17-85`, `src/services/outlets/record_cash.rs:16-43`,
  `src/services/outlets/close_shift.rs:18-77`
- `src/services/outlets/mod.rs:27-51`
- `src/models/cash_movement.rs:9-33`
- `database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:77-91`
- `build.rs:1-7`
- `CHANGELOG.md:7-16`
