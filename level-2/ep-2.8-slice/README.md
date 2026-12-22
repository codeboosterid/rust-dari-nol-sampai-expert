# Ep 2.8: Slice

Slice itu seperti stabilo di halaman buku pinjaman: kamu menandai sebagian teks tanpa menyalinnya.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_pakai_nomor`.

| Nama | Isi |
| --- | --- |
| `01_pakai_nomor` | Menyimpan posisi sebagai angka: rawan basi |
| `02_potong` | Memotong teks dengan `&kalimat[0..4]` |
| `03_range` | Rentang `..4`, `9..`, dan `..` |
| `04_ukuran_slice` | Ukuran `String` dan `&str` |
| `05_kata_pertama` | Fungsi yang mengembalikan slice |
| `06_emoji_panic` | Sengaja panic: memotong di tengah emoji |
| `07_hitung_huruf` | Byte dan huruf itu beda |
| `08_slice_dari_slice` | Slice dari slice |
| `09_kelewat_panic` | Sengaja panic: memotong melewati ujung teks |
| `10_slice_array` | Slice juga bisa dari array |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0502_stabilo_menjaga.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0502_stabilo_menjaga.rs` | Teks diubah saat stabilonya masih dipakai | Pakai slice-nya dulu, baru ubah teksnya |
| `e0277_lupa_ampersand.rs` | Lupa `&` di depan potongan | Tulis `&s[0..4]` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
