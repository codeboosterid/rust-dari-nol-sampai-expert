# Ep 3.11: Trait bound

Trait bound itu seperti syarat di lowongan kerja: "Dicari kurir motor, syarat SIM C". Pelamar tanpa SIM ditolak di meja pendaftaran, sebelum program jalan.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_hook`.

| Nama | Isi |
| --- | --- |
| `01_hook` | Hook: satu fungsi untuk Barista, Mekanik, dan Kurir |
| `02_trait_bound` | Fungsi generik dengan syarat `T: Keahlian` |
| `03_impl_trait_parameter` | Versi singkat: `&impl Keahlian` |
| `04_dua_syarat` | Dua syarat sekaligus: `Keahlian + Debug` |
| `05_where` | Syarat dipindah ke `where` supaya rapi |
| `06_impl_trait_kembalian` | Mengembalikan `impl Keahlian` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0599_tanpa_syarat.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0599_tanpa_syarat.rs` | T tanpa syarat tidak dijamin punya `kerja` | Tulis `T: Keahlian` |
| `e0277_tamu_tanpa_sertifikat.rs` | Tamu tidak punya sertifikat Keahlian | Impl Keahlian untuk Tamu, atau jangan kirim Tamu |
| `e0277_lupa_debug.rs` | Syarat Debug belum dipenuhi Mekanik | Tambah `#[derive(Debug)]` |
| `e0308_kembalian_beda_tipe.rs` | `impl Trait` hanya boleh satu tipe kembalian | Kembalikan satu tipe saja (beda tipe dibahas di Ep 3.14) |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
