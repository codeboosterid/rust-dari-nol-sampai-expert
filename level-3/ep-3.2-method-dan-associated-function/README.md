# Ep 3.2: Method dan associated function

Blok `impl` itu seperti loket layanan khusus formulir `Penduduk`. Method adalah layanan di loket itu, dan associated function seperti `Penduduk::baru` adalah loket pendaftaran yang mencetak formulir baru.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_fungsi_lepas`.

| Nama | Isi |
| --- | --- |
| `01_fungsi_lepas` | Fungsi biasa yang menerima `&Penduduk` |
| `02_method_pertama` | Fungsi yang sama dipindah ke blok `impl` jadi method |
| `03_dua_cara_panggil` | `alfira.perkenalan()` sama dengan `Penduduk::perkenalan(&alfira)` |
| `04_method_bool` | Method `&self` yang menjawab ya atau tidak |
| `05_method_mut_self` | `&mut self`: method yang mengubah isi formulir |
| `06_associated_function` | `Penduduk::baru`, pembuat formulir dengan `::` |
| `07_dua_blok_impl` | Satu struct boleh punya lebih dari satu blok `impl` |
| `08_laporan` | Laporan Ep 3.1 dengan `dari_teks` dan `tampilkan` |
| `09_kuis_tahun_depan` | Kuis: method `&self` yang membaca umur |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0424_lupa_self.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0424_lupa_self.rs` | Method lupa menulis `&self` | Tambah `&self` di parameter pertama |
| `e0596_ultah_tanpa_mut.rs` | Memanggil method `&mut self` pada variabel tanpa `mut` | Tulis `let mut alfira` |
| `e0382_setelah_diarsip.rs` | Method `self` mengambil alih formulir | Jangan pakai lagi, atau ganti jadi `&self` |
| `e0599_baru_pakai_titik.rs` | Associated function dipanggil dengan titik | Panggil dengan `Penduduk::baru(...)` |
| `e0594_kuis_ubah_lewat_self.rs` | Kuis: mengubah field lewat `&self` | Pakai `&mut self` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
