# jeruknipis-laravel-rust

Package Laravel for Rust untuk outlet, register, shift, dan kas.

- Crate: `jeruknipis-laravel`
- Provider: `JeruknipisServiceProvider`
- Target: Rust 1.99, edition 2024, `laravel-rust` 0.3.0

## Tipe

- `Outlet`, `Register`, `Shift`, `CashCount`, `CashMovement`.
- `ShiftStatus` (`Open`, `Closed`).
- `CashCountKind` (`Opening`, `Closing`, `Spot`).
- `CashMovementKind` (`Sale`, `Refund`, `Payout`, `Drop`, `Float`).
- `NewOutlet`, `NewRegister`, `OpenShift`, `NewCashMovement`, `ShiftSummary`.
- `Outlets`, `JerukError`.

## Aturan

- Key outlet unik global; key register unik per outlet.
- Outlet atau register dengan `active = false` menolak register baru dan shift baru.
  `set_outlet_active` dan `set_register_active` mengubah flag tanpa menghapus riwayat.
- Tarif pajak dan service charge adalah basis poin `0..=10000`.
- Satu register hanya boleh punya satu shift `open`. Register dikunci saat cek dan
  insert, sehingga dua pemanggil tidak bisa membuka shift bersamaan.
- Shift hanya bisa dibuka oleh kontak staf (`ContactKind::Staff`) dan register harus
  milik outlet yang disebut.
- `expected_cash = opening_float + jumlah semua cash movement`.
- `difference = counted_cash - expected_cash`; keduanya disimpan saat shift ditutup.
- Shift yang sudah ditutup tidak menerima cash movement dan tidak bisa ditutup lagi.
- Pengecekan order yang belum selesai dilakukan pemanggil, karena package ini tidak
  bergantung pada package order.
- Jumlah uang adalah integer minor unit; tidak ada floating point.

## Test

```sh
cargo test -p jeruknipis-laravel --all-targets --features sqlite
cargo clippy -p jeruknipis-laravel --all-targets --features sqlite -- -D warnings
```

## Instalasi

Crate tersedia di crates.io:

```toml
[dependencies]
jeruknipis-laravel = "0.1"
```

Daftarkan `JeruknipisServiceProvider`; lihat `docs/installation.md` untuk langkah lengkap.
