# Ep 1.3: Angka

Jenis angka itu seperti ukuran toples: `u8` toples kecil (0 sampai 255), `i64` toples besar yang juga muat angka minus.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_bulat`.

| Nama | Isi |
| --- | --- |
| `01_bulat` | Bilangan bulat: `i32`, `u16`, `i8`, `u64`, dan batasnya |
| `02_pecahan` | Bilangan pecahan `f64` dan `f32`, plus 0.1 + 0.2 |
| `03_operator` | Tambah, kurang, kali, bagi, sisa bagi |
| `04_konversi_as` | Mengubah jenis angka dengan `as` |
| `05_meluap_panic` | Sengaja panic: `u8` meluap. Coba juga dengan `--release` |
| `06_wrapping_saturating` | Pilih sendiri: muter balik atau mentok |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/lint_literal_kebesaran.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `lint_literal_kebesaran.rs` | 300 tidak muat di `u8` | Pakai jenis yang lebih besar, misalnya `u16` |
| `e0600_minus_u8.rs` | `u8` tidak bisa minus | Pakai jenis `i`, misalnya `i8` |
| `e0277_kali_campur.rs` | Mengalikan `i32` dengan `f64` | Ubah dulu dengan `as f64` |
| `lint_pasti_meluap.rs` | Compiler tahu 255 + 1 pasti meluap | Pakai jenis yang lebih besar |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
