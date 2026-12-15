# Errors

Every package operation returns `JerukResult<T>`, which is `Result<T, JerukError>`. This page
lists every variant, where it is raised, what to do, and which failures are safe to retry.

Package `jeruknipis-laravel` `0.1.8`, analyzed `2026-12-14`.

## Variants

The enum is defined in [`src/error.rs:6-88`](../src/error.rs#L6-L88).

| Variant | Fields | Meaning | Raised by |
| --- | --- | --- | --- |
| `InvalidKey` | `key` | A key is empty, longer than 150 bytes, or contains whitespace | `create`, `open_register`, `open_shift` |
| `InvalidName` | `name` | A name is empty or longer than 255 bytes | `create`, `open_register` |
| `InvalidTimezone` | `timezone` | A timezone is empty, longer than 64 bytes, or contains whitespace | `create` |
| `InvalidRate` | `rate` | A rate is outside `0..=10000` basis points | `create` |
| `InvalidAmount` | `amount` | A movement is zero, a cash value is negative, or a checked sum overflowed | `open_shift`, `record_cash`, `close_shift` |
| `DuplicateKey` | `key` | The key already belongs to a row | `create`, `open_register`, `open_shift` |
| `OutletNotFound` | `id` | No outlet has this ID | `open_register`, `open_shift`, `set_outlet_active` |
| `RegisterNotFound` | `id` | No register has this ID | `open_shift`, `set_register_active` |
| `OutletInactive` | `id` | The outlet is inactive | `open_register`, `open_shift` |
| `RegisterInactive` | `id` | The register is inactive | `open_shift` |
| `RegisterOutletMismatch` | `register`, `expected`, `actual` | The register belongs to another outlet | `open_shift` |
| `ShiftNotFound` | `id` | No shift has this ID | `record_cash`, `close_shift` |
| `ShiftAlreadyOpen` | `register` | The register already has an open shift | `open_shift` |
| `ShiftClosed` | `id` | The shift is not open | `record_cash`, `close_shift` |
| `StaffNotFound` | `id` | No Salakbali contact has this ID | `open_shift` |
| `NotStaff` | `id` | The contact exists but is not `ContactKind::Staff` | `open_shift` |
| `InvalidCurrency` | `currency`, `reason` | The code is not three ASCII uppercase letters | `create` |
| `Database` | `laravel::Error` | The framework or database failed | Any query or transaction |

`InvalidKey` also covers a reference longer than 255 bytes, because
`normalize_reference` raises it ([`src/support/normalize_reference.rs:15-19`](../src/support/normalize_reference.rs#L15-L19)).
There is no `InvalidReference` variant.

`InvalidAmount` covers three different situations:

- `amount(0)` rejects a zero movement ([`src/support/amount.rs:3-9`](../src/support/amount.rs#L3-L9)).
- `cash(value)` rejects a negative opening float or counted cash
  ([`src/support/cash.rs:3-9`](../src/support/cash.rs#L3-L9)).
- A checked sum in `close_shift` reports the offending movement amount or the counted cash
  ([`src/services/outlets/close_shift.rs:34-44`](../src/services/outlets/close_shift.rs#L34-L44)).

## Nested errors

`JerukError::Database` is the catch-all for anything the package does not model. It wraps
`laravel::Error`, which can contain:

- a database query or connection error;
- a `SalakError` from the staff contact lookup;
- an event listener error from `ShiftClosed`.

The transaction closures return `laravel::Result<T>`. `unpack` downcasts back to `JerukError`
when the error started as one, otherwise it wraps the framework error in `Database`
([`src/error.rs:96-102`](../src/error.rs#L96-L102)).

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

`InvalidCurrency` is mapped before the transaction starts, so it stays typed
([`src/support/normalize_currency.rs:5-12`](../src/support/normalize_currency.rs#L5-L12)).

A contact lookup failure therefore appears as `JerukError::Database`, not as a Salakbali
variant. To inspect the cause, walk the `laravel::Error` chain.

## Message text is not a contract

The `thiserror` messages are for logs and humans. Match on the variant and its fields, not on
the formatted string. The wording can change without a semver break.

```rust
match error {
    JerukError::ShiftClosed(id) => { /* already closed */ }
    JerukError::Database(inner) => { /* inspect inner */ }
    other => return Err(other),
}
```

## Status and retry rules

| Error | Committed? | Retry? | Action |
| --- | --- | --- | --- |
| `InvalidKey`, `InvalidName`, `InvalidTimezone`, `InvalidRate`, `InvalidAmount`, `InvalidCurrency` | No | No | Fix the input |
| `OutletNotFound`, `RegisterNotFound`, `ShiftNotFound`, `StaffNotFound` | No | No | Load or create the missing row |
| `OutletInactive`, `RegisterInactive`, `NotStaff` | No | No | Choose an active outlet, register, or staff contact |
| `RegisterOutletMismatch` | No | No | Pass the register's real outlet |
| `ShiftAlreadyOpen` | No | No | Find the open shift instead of opening another |
| `DuplicateKey` | No | No | Re-read the existing row, or choose a new key |
| `ShiftClosed` on `close_shift` | Yes, if the first close succeeded | Treat as closed | Do not close again |
| `ShiftClosed` on `record_cash` | No | No | Do not add cash to a closed shift |
| `Database` before a commit | Unknown | Only if the cause is transient | Re-read state before retrying |
| `Database` from a listener after close | Yes | Close is durable | Reconcile the missing listener effect |

### `record_cash` is not idempotent

The movement table has no unique business key
([`database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs:77-91`](../database/migrations/2027_01_10_000500_jeruknipis_create_outlet_tables.rs#L77-L91)).
A retry after a timeout can insert a second movement and add the amount twice. Re-read the
shift and its movements before retrying, or guard the call in the consumer.

### A listener failure follows a successful close

`close_shift` dispatches `ShiftClosed` after the transaction commits
([`src/services/outlets/close_shift.rs:67-76`](../src/services/outlets/close_shift.rs#L67-L76)).
If the listener fails, the method returns an error, but the shift is already closed. A retry
returns `ShiftClosed`. Treat the close as done and repair the listener effect separately.

### A retried `open_shift` does not return the first shift

`open_shift` has no idempotency key. A retry with the same key returns `DuplicateKey`, and a
retry with a new key returns `ShiftAlreadyOpen` while the first shift is open. To recover, find
the open shift for the register and reuse it.

## Common mistakes

### Matching the formatted message

The message is not stable. Match the variant.

### Expecting `DuplicateKey` from every write

`create`, `open_register`, and `open_shift` pre-check duplicates. A concurrent duplicate can
reach the database unique index and surface as `Database` instead. The unique indexes are the
final guard.

### Expecting a reference-specific error

A reference longer than 255 bytes returns `InvalidKey`, with the reference text in the `key`
field. There is no separate reference variant.

### Treating `InvalidAmount` as only a negative value

A zero movement returns `InvalidAmount(0)`. A negative opening float or counted cash also
returns it. So does a checked overflow during close.

### Treating `NotStaff` as a missing contact

`StaffNotFound` means no contact has the ID. `NotStaff` means the contact exists but is a
customer or supplier. The fix differs: create a contact versus change the chosen contact.

### Treating `ShiftClosed` on close as a failure

If the caller retries after an ambiguous timeout, the first close may have succeeded.
`ShiftClosed` then means already closed, not broken.

### Expecting the package to check order state

The package does not depend on the order package. The caller checks unfinished orders before
`close_shift`.

### Expecting a cash count error

`CashCount` has no service method and `close_shift` does not read the table. A missing count is
not an error; the caller supplies the total as `counted_cash`.

### Assuming `Database` means only SQL

`Database` also wraps contact lookup failures and event listener failures. Inspect the chain
before deciding whether a retry is safe.

### Assuming an inactive staff contact is rejected

The contact lookup checks `kind` only. `active` is not read. An inactive `Staff` contact can open
a shift.

## Sources

- `src/error.rs:1-103`
- `src/services/outlets/create.rs:14-37`
- `src/services/outlets/open_register.rs:13-40`
- `src/services/outlets/open_shift.rs:17-85`
- `src/services/outlets/record_cash.rs:16-43`
- `src/services/outlets/close_shift.rs:18-77`
- `src/services/outlets/set_outlet_active.rs:12-18`
- `src/services/outlets/set_register_active.rs:12-22`
- `src/support/amount.rs:3-9`, `src/support/cash.rs:3-9`,
  `src/support/normalize_reference.rs:3-22`, `src/support/normalize_currency.rs:5-12`
- `tests/outlets.rs:129-207`
