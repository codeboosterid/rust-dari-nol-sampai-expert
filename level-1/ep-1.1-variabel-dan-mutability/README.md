# Ep 1.1: Variabel dan mutability

Variabel itu seperti toples berlabel. Di Rust toplesnya disegel dulu; kalau mau isinya bisa diganti, pakai `mut` (toples tutup ulir).

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_toples`.

| Nama | Isi |
| --- | --- |
| `01_toples` | Dua variabel: angka dan teks |
| `02_skor_mut` | Skor diganti dan ditambah bonus, berkat `mut` |
| `03_shadowing` | Shadowing: toples baru dengan label yang sama |
| `04_ruangan` | Variabel di dalam blok `{}` hanya hidup di ruangan itu |
| `05_rahasia_di_luar` | Perbaikan: variabel dipindah ke luar ruangan |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0384_skor.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0384_skor.rs` | Mengganti skor tanpa `mut` | Tulis `let mut skor` |
| `e0308_skor_teks.rs` | Toples angka diisi teks | Isi dengan angka, atau pakai shadowing |
| `e0425_rahasia.rs` | Memakai variabel setelah ruangannya selesai | Pindahkan `let` ke luar ruangan |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
