# jeruknipis-laravel-rust

Package Laravel for Rust untuk outlet, register, shift, dan kas pada backend kafe `kedondongmasam`.

- Crate: `jeruknipis-laravel`
- Provider: `JerukNipisServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0
- Desain sistem dan DAG: `../kedondongmasam-laravel-rust/PLAN.md`
- Aturan wajib: `../kedondongmasam-laravel-rust/AGENTS.md`

## Test

```sh
cargo test -p jeruknipis-laravel --all-targets --features sqlite
cargo clippy -p jeruknipis-laravel --all-targets --features sqlite -- -D warnings
```
