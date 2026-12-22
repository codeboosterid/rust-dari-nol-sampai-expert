# Ep 3.5: Enum

Enum itu seperti saklar pilihan: posisinya ditentukan dari pabrik dan hanya satu yang aktif. Varian dengan data seperti posisi saklar yang punya slot isian sendiri.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_pakai_teks`.

| Nama | Isi |
| --- | --- |
| `01_pakai_teks` | Cara bayar sebagai teks: salah ketik lolos begitu saja |
| `02_enum_dasar` | Enum `Bayar` dengan tiga posisi |
| `03_match_enum` | `match` untuk setiap posisi saklar |
| `04_ukuran` | Ukuran enum tanpa isian |
| `05_varian_dengan_data` | Varian tuple dan varian struct |
| `06_match_dengan_data` | Membongkar isian varian di `match` |
| `07_method_enum` | Method di blok `impl` enum |
| `08_kuis_garis_bawah` | Kuis: `_` menangkap sisa posisi |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0599_salah_ketik_varian.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0599_salah_ketik_varian.rs` | Varian yang tidak ada (`Tranfer`) | Tulis nama varian yang benar |
| `e0004_lupa_cabang.rs` | `match` lupa satu posisi | Tambah cabang `Bayar::Qris` |
| `e0609_akses_isian_langsung.rs` | Membaca isian varian dengan `.0` | Buka dengan `match` atau `if let` |
| `e0369_banding_enum.rs` | Membandingkan enum dengan `==` | Pakai `match` (atau derive PartialEq, Ep 3.12) |
| `e0425_lupa_awalan.rs` | Menulis `Tunai` tanpa `Bayar::` | Tulis `Bayar::Tunai` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
