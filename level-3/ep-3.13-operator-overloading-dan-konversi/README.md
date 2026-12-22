# Ep 3.13: Operator overloading dan konversi

Operator overloading itu seperti mengajari kalkulator kasir cara menjumlah `Harga`. `From`/`Into` seperti top up e-wallet yang selalu berhasil, dan `TryFrom` seperti tarik tunai ATM kelipatan 50 ribu yang bisa ditolak.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_add`.

| Nama | Isi |
| --- | --- |
| `01_add` | Impl Add: `Harga + Harga` |
| `02_mul` | Impl Mul: `Harga * porsi` |
| `03_index` | Impl Index: `nota[0]` |
| `04_from_into` | Impl From, lalu `into()` ikut gratis |
| `05_tryfrom` | Impl TryFrom: tarik tunai kelipatan 50 ribu |
| `06_u8_try_from` | TryFrom bawaan: 200 dan 300 ke `u8` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0369_tanpa_add.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0369_tanpa_add.rs` | Menjumlah Harga sebelum diajari | Tulis `impl Add for Harga` |
| `e0046_lupa_output.rs` | Impl Add tanpa `type Output` | Tambah `type Output = Harga;` |
| `e0277_kali_terbalik.rs` | `3 * soto`: urutan terbalik belum diajari | Tulis `soto * 3`, atau impl `Mul<Harga> for u32` |
| `e0282_into_tanpa_tipe.rs` | `into()` tanpa tujuan tipe | Tulis `let b: Harga = ...` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
