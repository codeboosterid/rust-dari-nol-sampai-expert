# Ep 3.6: match mendalam

`match` itu seperti daftar aturan petugas kasir: dibaca dari atas, dan aturan pertama yang cocok yang dipakai. Guard adalah syarat tambahan di satu aturan.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_guard`.

| Nama | Isi |
| --- | --- |
| `01_guard` | Syarat tambahan `if` di cabang match |
| `02_urutan_cabang` | Urutan cabang menentukan hasilnya |
| `03_pola_struct` | Membongkar struct di pola |
| `04_pola_tuple` | Membongkar tuple: jarak dan berat sekaligus |
| `05_match_satu_kasus` | `match` panjang untuk satu kasus saja |
| `06_if_let` | Versi singkatnya: `if let` |
| `07_let_else` | `let else`: keluar lebih awal kalau tidak cocok |
| `08_while_let` | `while let` memproses nota satu per satu |
| `09_kuis_if_let` | Kuis: `if let` untuk varian tanpa isian |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0004_guard_kurang.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0004_guard_kurang.rs` | Semua cabang Qris punya guard, sisanya tidak tertangkap | Tambah cabang tanpa guard |
| `e0005_let_tanpa_else.rs` | `let` dengan pola yang bisa gagal | Tambah `else` |
| `e0005_kuis_let.rs` | Kuis: `let Bayar::Transfer(..) = ...` tanpa else | Pakai `let else` atau `if let` |
| `e0382_if_let_memindah.rs` | `if let` tanpa `&` memindah isinya | Tulis `= &faiz` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
