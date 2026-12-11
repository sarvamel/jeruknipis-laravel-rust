# jeruknipis-laravel

`jeruknipis-laravel` menyediakan outlets, registers, shifts, and cash counts untuk aplikasi Laravel for Rust.

Provider `JerukNipisServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use jeruknipis_laravel::JerukNipisServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(JerukNipisServiceProvider);
    })
    .create();
```
