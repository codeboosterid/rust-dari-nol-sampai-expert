# Ep 3.10: Trait dasar

Trait itu seperti sertifikat keahlian: punya SIM boleh nyetir. Sertifikat menyebut keahliannya, cara tiap pemegang boleh beda, dan petugas cukup mengecek sertifikatnya.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_tanpa_trait`.

| Nama | Isi |
| --- | --- |
| `01_tanpa_trait` | Barista dan Kurir punya method masing-masing, namanya beda-beda |
| `02_trait_pertama` | Trait `Keahlian` dipakai Barista dan Mekanik |
| `03_implementasi_bawaan` | Method bawaan di trait, boleh ditimpa |
| `04_kuis_dua_trait` | Kuis: satu struct, dua trait |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0046_lupa_method.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0046_lupa_method.rs` | Impl trait tanpa method wajibnya | Tulis method `kerja` |
| `e0599_belum_impl.rs` | Memanggil method trait yang belum diimpl | Tulis `impl Keahlian for Kurir` |
| `e0053_tanda_tangan_beda.rs` | Bentuk method beda dengan di trait | Samakan parameter dan tipe kembaliannya |
| `e0407_bukan_anggota.rs` | Method tambahan di blok impl trait | Pindahkan ke `impl Barista` biasa |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
