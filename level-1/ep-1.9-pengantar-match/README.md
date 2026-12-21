# Ep 1.9: Pengantar match

`match` itu seperti mesin sortir paket: tiap nilai diarahkan ke jalur yang cocok, dan tidak boleh ada nilai yang tidak kebagian jalur.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_pakai_else_if`.

| Nama | Isi |
| --- | --- |
| `01_pakai_else_if` | Nama hari dengan deretan `else if` |
| `02_match_hari` | Versi `match`, lebih rapi |
| `03_match_bool` | `match` untuk `bool` tanpa `_` |
| `04_match_ekspresi` | `match` yang menghasilkan nilai |
| `05_banyak_pola` | Beberapa pola sekaligus dengan `|` |
| `06_rentang` | Pola rentang untuk grade nilai |
| `07_huruf` | Vokal atau konsonan |
| `08_garis_bawah_di_atas` | `_` ditaruh paling atas: arm lain tidak pernah kebagian |
| `09_blok_arm` | Arm dengan blok `{}` berisi beberapa baris |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0004_tanpa_garis_bawah.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0004_tanpa_garis_bawah.rs` | Ada nilai yang tidak kebagian jalur | Tambah arm `_` |
| `e0308_arm_beda_jenis.rs` | Arm menghasilkan jenis yang berbeda | Samakan jenis hasil semua arm |
| `sintaks_lupa_panah.rs` | Pakai `=` bukan `=>` | Tulis `=>` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
