# Ep 3.9: Generics

Generics itu wadah serba guna: bentuknya sama, isinya bebas. Seperti toples kue di etalase warung; sekali diisi nastar, ia jadi toples nastar.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_tanpa_generics`.

| Nama | Isi |
| --- | --- |
| `01_tanpa_generics` | Dua struct toples yang isinya hampir sama |
| `02_toples_generik` | Satu `Toples<T>` untuk angka maupun teks |
| `03_impl_generik` | Blok `impl<T>` dengan `baru` dan `ambil` |
| `04_fungsi_generik` | Fungsi generik `tukar<T>` |
| `05_enum_generik` | Enum generik `Kotak<T>` |
| `06_turbofish` | Memberi tahu tipe dengan turbofish `::<u32>` |
| `07_kuis_toples_gula` | Kuis: toples berisi `f64` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0308_isi_beda.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0308_isi_beda.rs` | Toples angka diisi teks | T dipilih sekali; pakai toples lain |
| `e0425_lupa_t_di_impl.rs` | Menulis `impl Toples<T>` tanpa `impl<T>` | Tulis `impl<T> Toples<T>` |
| `e0308_tukar_beda_jenis.rs` | Dua argumen beda jenis untuk satu T | Kirim dua nilai sejenis |
| `e0284_tebak_tipe_gagal.rs` | Compiler tidak tahu `parse` ke tipe apa | Tulis `let uang: u32` atau turbofish |
| `e0282_kuis_none.rs` | Kuis: `None` tanpa keterangan tipe | Tulis `Option<u32>` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
