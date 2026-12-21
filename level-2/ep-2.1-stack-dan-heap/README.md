# Ep 2.1: Stack dan heap

Stack itu meja kerja: cepat, kecil, rapi. Heap itu gudang: luas, tapi perlu catatan lokasi untuk menemukan barangnya.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_ukuran`.

| Nama | Isi |
| --- | --- |
| `01_ukuran` | Berapa byte tempat yang dipakai tiap jenis data |
| `02_fungsi_di_meja` | Variabel fungsi ditaruh di meja, lalu dibereskan |
| `03_meja_penuh_crash` | Sengaja crash: rekursi tanpa henti bikin meja penuh (stack overflow) |
| `04_array_const` | Ukuran array dari `const`: tetap di meja |
| `05_vec_gudang` | Ukuran dari variabel: pakai `vec!`, disimpan di gudang |
| `06_string_tumbuh` | String tumbuh di gudang: `len` dan `capacity` |
| `07_alamat` | Alamat di meja dan alamat di gudang |
| `08_scope` | Rak di gudang dikembalikan saat pemiliknya selesai |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0435_ukuran_array_variabel.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0435_ukuran_array_variabel.rs` | Ukuran array dari variabel biasa | Pakai `const`, atau `vec!` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
