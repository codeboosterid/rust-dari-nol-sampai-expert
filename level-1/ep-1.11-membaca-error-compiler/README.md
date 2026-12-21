# Ep 1.11: Membaca error compiler

Pesan error compiler itu seperti laporan inspeksi: ada kode masalah, lokasi baris, penjelasan, dan saran perbaikan. Bacanya dari laporan paling atas.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_peringatan`.

| Nama | Isi |
| --- | --- |
| `01_peringatan` | Jalan dengan dua peringatan: `mut` tidak perlu dan variabel tidak dipakai |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0308_anatomi_error.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0308_anatomi_error.rs` | Bahan bedah: satu error lengkap dengan semua bagiannya | Isi `umur` dengan angka |
| `sintaks_lupa_titik_koma.rs` | Dua kesalahan, compiler melapor yang pertama dulu | Tambah `;` lalu compile lagi |
| `e0425_salah_ketik_variabel.rs` | Setelah `;` diperbaiki, muncul laporan berikutnya | Tulis `total` |
| `e0308_error_berantai.rs` | Satu kesalahan memicu laporan di tempat lain | Cari sumber masalahnya, bukan cuma baris yang ditunjuk |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
