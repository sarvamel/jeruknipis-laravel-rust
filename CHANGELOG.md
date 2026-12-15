# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## 0.1.8 - 2026-12-15

### Changed

- Bump crate and internal dependency versions for release consistency.

## 0.1.0 - 2026-12-11

### Added

- Outlets in `jeruknipis_outlets` and registers in `jeruknipis_registers`.
- Shifts in `jeruknipis_shifts`, denomination counts in `jeruknipis_cash_counts`, and cash
  movements in `jeruknipis_cash_movements`.
- `Outlets::create`, `open_register`, `open_shift`, `record_cash`, and `close_shift`.
- One open shift per register, enforced under a register row lock.
- Cash reconciliation with `expected_cash`, `counted_cash`, and `difference`.
