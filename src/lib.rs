//! Outlets, registers, shifts, and cash counts for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! Outlets live in `jeruknipis_outlets`, registers in `jeruknipis_registers`, shifts in
//! `jeruknipis_shifts`, denomination counts in `jeruknipis_cash_counts`, and cash movements
//! in `jeruknipis_cash_movements`. [`Outlets`] creates outlets and registers, opens
//! shifts, records cash, and closes shifts with a cash reconciliation.
//!
//! ```no_run
//! use laravel::Application;
//! use jeruknipis_laravel::JeruknipisServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(JeruknipisServiceProvider);
//!     })
//!     .create();
//! ```

mod error;
mod events;
mod integration;
mod models;
mod provider;
mod services;
mod support;

pub use error::{JerukError, JerukResult};
pub use events::ShiftClosed;
pub use integration::{
    HasOutlet, HasRegister, HasShift, OUTLET_COLUMN, OUTLET_TABLE, OutletId, REGISTER_COLUMN, REGISTER_TABLE,
    RegisterId, SHIFT_COLUMN, SHIFT_TABLE, ShiftId, outlet_column, register_column, shift_column,
};
pub use models::{CashCount, CashCountKind, CashMovement, CashMovementKind, Outlet, Register, Shift, ShiftStatus};
pub use provider::JeruknipisServiceProvider;
pub use services::outlets::Outlets;
pub use support::{NewCashMovement, NewOutlet, NewRegister, OpenShift, ShiftSummary};
