# jeruknipis-laravel

`jeruknipis-laravel` menyediakan outlet, register, shift, dan kas untuk aplikasi
Laravel for Rust. Package ini menyimpan uang sebagai integer minor unit dan tidak
mengetahui order atau pembayaran.

Provider `JeruknipisServiceProvider` mendaftarkan migrasi package. Daftarkan provider
di aplikasi:

```rust
use laravel::Application;
use jeruknipis_laravel::JeruknipisServiceProvider;

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(JeruknipisServiceProvider);
    })
    .create();
```

`Outlets` adalah service tanpa state:

```rust
use jeruknipis_laravel::{NewOutlet, Outlets};

let outlets = Outlets::new();
let outlet = outlets
    .create(NewOutlet::new("kemang", "Kemang", "Asia/Jakarta", "IDR"))
    .await?;
```
