# Ep 2.9: String vs &str

`String` itu buku milikmu sendiri: boleh ditulisi dan ditambah. `&str` itu halaman yang distabilo: cuma bisa dibaca.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_literal`.

| Nama | Isi |
| --- | --- |
| `01_literal` | Teks dalam kutip itu `&str` |
| `02_ubah_string` | Hanya `String` yang bisa tumbuh |
| `03_konversi` | Bolak-balik `&str` dan `String` |
| `04_parameter_str` | Parameter `&str` menerima dua-duanya |
| `05_gabung_format` | Menggabung teks dengan `format!` |
| `06_kembali_str_atau_string` | Kapan mengembalikan `&str`, kapan `String` |
| `07_split_whitespace` | Memecah kalimat jadi kata |
| `08_membandingkan` | Membandingkan `String` dengan `&str` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0599_str_tidak_bisa_tumbuh.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0599_str_tidak_bisa_tumbuh.rs` | `push_str` di `&str` | Pakai `String::from` dan `mut` |
| `e0308_parameter_string.rs` | Literal dikirim ke parameter `&String` | Ganti parameternya jadi `&str` |
| `e0382_plus_memindah.rs` | `+` memindah teks di kiri | Pakai `format!` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
