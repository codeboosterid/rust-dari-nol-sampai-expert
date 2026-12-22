# Ep 3.14: Trait object

Trait object itu seperti slot daftar piket kerja bakti: slotnya cukup bersyarat punya sertifikat, dan siapa orangnya baru dilihat saat hari H. `Box` adalah lemari di gudang.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_ref_dyn`.

| Nama | Isi |
| --- | --- |
| `01_ref_dyn` | Array `&dyn Keahlian` berisi tiga tipe berbeda |
| `02_box_dyn` | Array `Box<dyn Keahlian>` |
| `03_kembalikan_box_dyn` | Mengembalikan tipe berbeda lewat `Box<dyn Keahlian>` |
| `04_statis_dan_dinamis` | Static dispatch dan dynamic dispatch, plus ukuran pointernya |
| `05_kuis_satu_petugas` | Kuis: satu petugas di `Box<dyn>` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0308_array_campur_tipe.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0308_array_campur_tipe.rs` | Array berisi Barista, Mekanik, dan Kurir langsung | Pakai `&dyn Keahlian` atau `Box<dyn Keahlian>` |
| `e0746_dyn_tanpa_box.rs` | Mengembalikan `dyn Keahlian` tanpa Box | Tulis `Box<dyn Keahlian>` |
| `e0038_tidak_dyn_compatible.rs` | Trait yang mengembalikan `Self` tidak bisa jadi dyn | Pakai generik, atau ubah trait-nya |
| `e0599_method_di_luar_trait.rs` | Memanggil method milik Barista lewat `&dyn Keahlian` | Masukkan method ke trait |
| `e0308_kuis_campur.rs` | Kuis: array campur tipe tanpa dyn | Pakai `Box<dyn Keahlian>` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
