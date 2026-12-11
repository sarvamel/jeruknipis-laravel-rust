//! Outlets, registers, shifts, and cash counts for [Laravel for Rust](https://crates.io/crates/laravel-rust).
//!
//! [`JerukNipisServiceProvider`] registers the package's migrations. Register it in
//! your application:
//!
//! ```no_run
//! use laravel::Application;
//! use jeruknipis_laravel::JerukNipisServiceProvider;
//!
//! let _app = Application::configure()
//!     .with_providers(|providers| {
//!         providers.add(JerukNipisServiceProvider);
//!     })
//!     .create();
//! ```

mod provider;

pub use provider::JerukNipisServiceProvider;
