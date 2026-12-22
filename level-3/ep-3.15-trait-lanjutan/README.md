# Ep 3.15: Trait lanjutan

Sertifikat keahlian sekarang punya kolom tambahan: TARIF RESMI (associated const) dan HASIL KERJA (associated type). Supertrait seperti SIM B1 yang hanya untuk pemilik SIM A.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_associated_const`.

| Nama | Isi |
| --- | --- |
| `01_associated_const` | Konstanta di trait: tarif per jam |
| `02_associated_type` | Tipe terkait: hasil kerja tiap keahlian |
| `03_trait_generik` | Trait generik `Bayar<T>` dengan dua impl |
| `04_supertrait` | Supertrait: `Pelatih` butuh `Keahlian` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0046_lupa_const.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0046_lupa_const.rs` | Impl Tarif tanpa mengisi `PER_JAM` | Isi `const PER_JAM` |
| `e0038_const_tidak_dyn.rs` | Trait berisi const tidak bisa jadi dyn | Pisahkan const ke trait lain |
| `e0119_impl_dua_kali.rs` | Dua impl associated type untuk tipe yang sama | Pakai trait generik kalau butuh lebih dari satu |
| `e0277_supertrait_belum_dipenuhi.rs` | Impl Pelatih untuk Kurir yang belum punya Keahlian | Impl Keahlian dulu |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
