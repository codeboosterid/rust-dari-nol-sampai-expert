# Ep 3.8: Result

Result itu paket kiriman: bisa sampai (`Ok`) atau gagal (`Err`). Paket yang gagal membawa surat keterangan dari kurir, jadi kamu tahu alasannya.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_hook`.

| Nama | Isi |
| --- | --- |
| `01_hook` | Hook: dua teks diubah jadi angka |
| `02_pakai_option` | Dengan Option: gagal tapi tanpa keterangan |
| `03_paket_sendiri` | Paket buatan sendiri dari enum, gagal plus alasan |
| `04_result` | Versi bawaan Rust: `Result<u32, String>` |
| `05_parse` | `parse` mengembalikan Result |
| `06_unwrap_panic` | Sengaja panic: `unwrap` pada paket gagal |
| `07_expect_panic` | Sengaja panic: `expect` dengan catatan |
| `08_is_ok_unwrap_or` | `is_ok`, `is_err`, dan `unwrap_or` |
| `09_result_diabaikan` | Result diabaikan: jalan, tapi compiler mengingatkan |
| `10_kuis_parse_berhasil` | Kuis: `parse` yang berhasil |
| `11_kuis_parse_panic` | Kuis: sengaja panic, teks bukan angka |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0308_lupa_ok.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0308_lupa_ok.rs` | Mengembalikan angka tanpa `Ok(...)` | Bungkus dengan `Ok` |
| `e0004_lupa_err.rs` | `match` lupa cabang `Err` | Tambah cabang `Err` |
| `e0308_kuis_paket_jadi_angka.rs` | Kuis: Result dipakai seperti `u32` | Buka paketnya dulu |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
