# Ep 3.1: Struct

Struct itu seperti cetakan formulir KTP: menentukan kolom apa saja yang ada dan jenis isinya.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 03_struct_pertama`.

| Nama | Isi |
| --- | --- |
| `01_tanpa_struct` | Data dua orang di enam variabel lepas |
| `02_pakai_tuple` | Data jadi satu, tapi isinya cuma bernomor |
| `03_struct_pertama` | Cetakan `Penduduk` dan satu formulir terisi |
| `04_ubah_field` | Mengubah field dengan `mut` |
| `05_field_init_shorthand` | Nama field sama dengan nama variabel, tulis sekali |
| `06_struct_update` | Menyalin sisa kolom dengan `..alfira` |
| `07_clone_daerah` | Clone, supaya data Alfira tetap utuh |
| `08_laporan` | Project Ep 2.10 dirapikan jadi struct `Laporan` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0063_kolom_kosong.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0063_kolom_kosong.rs` | Ada kolom yang lupa diisi | Isi semua field |
| `e0594_tanpa_mut.rs` | Mengubah field tanpa `mut` | Tambah `mut` di `let` |
| `e0382_daerah_pindah.rs` | `daerah` sudah pindah pemilik | Clone dulu `daerah`-nya |
| `e0106_field_str.rs` | Field `&str` butuh lifetime | Pakai `String` dulu |
| `e0277_cetak_langsung.rs` | Struct belum bisa dicetak langsung | Cetak per field |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
