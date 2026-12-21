# Ep 0.1: Kenapa Rust?

Compiler Rust itu seperti pemeriksa bangunan: rancanganmu dicek dulu sebelum rumahnya berdiri, jadi kesalahan ketahuan sebelum program jalan.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_halo`.

| Nama | Isi |
| --- | --- |
| `01_halo` | Program Rust pertama: mencetak dua baris |
| `02_harga_mut` | Pakai `mut` supaya harga boleh diganti |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0384_ubah_harga.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0384_ubah_harga.rs` | Mengganti isi variabel tanpa `mut` | Tulis `let mut harga` |
| `e0308_stok_teks.rs` | Angka `u32` diisi teks | Isi dengan angka, misalnya `10` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
