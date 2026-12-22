# Ep 3.7: Option

Option itu kotak yang mungkin berisi (`Some`), mungkin kosong (`None`). Isinya baru bisa dipakai setelah kotaknya dibuka.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_angka_nol`.

| Nama | Isi |
| --- | --- |
| `01_angka_nol` | Menu tidak ada dianggap 0: total jadi salah tanpa ketahuan |
| `02_kotak_sendiri` | Kotak buatan sendiri dari enum |
| `03_option` | Versi bawaan Rust: `Option<u32>` |
| `04_unwrap_panic` | Sengaja panic: `unwrap` membuka paksa kotak kosong |
| `05_expect_panic` | Sengaja panic: `expect` membuka paksa dengan catatan |
| `06_unwrap_or` | Isi cadangan dengan `unwrap_or` |
| `07_kuis_unwrap_or` | Kuis: `unwrap_or` pada kotak yang berisi |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0369_tambah_option.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0369_tambah_option.rs` | Menjumlahkan dua kotak tanpa dibuka | Buka dulu dengan `match` |
| `e0308_lupa_some.rs` | Mengembalikan angka tanpa `Some(...)` | Bungkus dengan `Some` |
| `e0004_lupa_none.rs` | `match` lupa cabang `None` | Tambah cabang `None` |
| `e0308_kuis_kotak_jadi_angka.rs` | Kuis: `Option<u32>` dipakai seperti `u32` | Buka kotaknya dulu |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
