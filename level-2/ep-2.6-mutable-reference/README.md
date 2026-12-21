# Ep 2.6: Mutable reference

`&mut` itu seperti pulpen untuk mengedit dokumen: hanya satu orang yang boleh memegangnya pada satu waktu.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_pinjam_pulpen`.

| Nama | Isi |
| --- | --- |
| `01_pinjam_pulpen` | Fungsi meminjam pulpen dan mengubah catatan |
| `02_rapi_tanpa_return` | Versi rapi Ep 2.4: tidak perlu mengembalikan kunci |
| `03_bergantian` | Pulpen dipakai bergantian |
| `04_baca_dulu` | Selesai membaca dulu, baru mengedit |
| `05_ubah_angka` | Mengubah angka lewat `&mut` dan `*` |
| `06_pulpen_di_ruangan` | Pulpen dikembalikan saat keluar ruangan |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0596_variabel_tanpa_mut.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0596_variabel_tanpa_mut.rs` | Variabelnya sendiri tidak `mut` | Tulis `let mut catatan` |
| `e0308_lupa_mut_saat_memanggil.rs` | Memanggil dengan `&`, bukan `&mut` | Tulis `&mut catatan` |
| `e0499_dua_pulpen.rs` | Dua pulpen sekaligus | Pakai bergantian |
| `e0502_baca_sambil_tulis.rs` | Diedit saat masih dibaca | Selesaikan bacaan dulu |
| `e0368_lupa_bintang.rs` | Menambah ke pinjaman, bukan isinya | Tulis `*skor += 10` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
