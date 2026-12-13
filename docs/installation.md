# Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
jeruknipis-laravel = "0.1"
```

Daftarkan provider di aplikasi:

```rust
use laravel::Application;
use jeruknipis_laravel::JeruknipisServiceProvider;

Application::configure()
    .with_providers(|providers| {
        providers.add(JeruknipisServiceProvider);
    })
    .create();
```

Jalankan migrasi aplikasi:

```sh
laravel migrate
```

Provider mendaftarkan direktori migrasi package. Package tidak memilih driver database;
aplikasi mengaktifkan driver pada dependency `laravel-rust` miliknya, misalnya
`database-postgres` atau `database-sqlite`.
