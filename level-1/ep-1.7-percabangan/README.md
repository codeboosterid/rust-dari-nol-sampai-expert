# Ep 1.7: Percabangan

Percabangan itu seperti persimpangan jalan: program memilih satu jalan sesuai syaratnya.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_if_dasar`.

| Nama | Isi |
| --- | --- |
| `01_if_dasar` | `if` sederhana |
| `02_if_else` | `if` dan `else` |
| `03_else_if` | Grade dengan `else if` berjenjang |
| `04_urutan_salah` | Urutan syarat salah: 92 dapat grade C |
| `05_syarat_gabung` | Dua syarat sekaligus dengan `&&` |
| `06_if_ekspresi` | `if` yang menghasilkan nilai |
| `07_return_awal` | Keluar lebih awal dengan `return` |
| `08_kurung_warning` | Jalan, tapi compiler bilang kurungnya tidak perlu |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0308_angka_jadi_syarat.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0308_angka_jadi_syarat.rs` | Angka dipakai sebagai syarat `if` | Tulis perbandingan: `saldo > 0` |
| `e0308_cabang_beda_jenis.rs` | Cabang `if` dan `else` beda jenis | Samakan jenis hasilnya |
| `e0317_tanpa_else.rs` | `if` sebagai nilai tanpa `else` | Tambah cabang `else` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
