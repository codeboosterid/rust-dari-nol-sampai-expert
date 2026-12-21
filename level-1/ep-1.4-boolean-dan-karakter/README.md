# Ep 1.4: Boolean dan karakter

Boolean itu seperti saklar lampu: cuma ada `true` atau `false`. Karakter (`char`) itu satu huruf atau simbol, termasuk emoji.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_bool`.

| Nama | Isi |
| --- | --- |
| `01_bool` | Nilai `true` dan `false` |
| `02_perbandingan` | Membandingkan: `==`, `!=`, `>`, `<=` |
| `03_dan_atau` | Menggabung syarat dengan `&&` dan `||` |
| `04_char` | Satu karakter, termasuk emoji kepiting |
| `05_nomor_karakter` | Nomor di balik karakter dengan `as u32` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0277_banding_campur.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0277_banding_campur.rs` | Membandingkan bulat dengan pecahan | Samakan jenisnya: `75` atau `80.0` |
| `e0308_angka_bukan_bool.rs` | Angka dipakai sebagai syarat | Tulis perbandingannya, misalnya `saldo > 0` |
| `e0308_kutip_dua.rs` | `char` pakai kutip dua | Pakai kutip satu: `'A'` |
| `char_dua_huruf.rs` | Dua huruf dalam satu `char` | Pakai `&str`: `"FH"` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
