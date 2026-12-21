# Ep 2.3: Clone dan Copy

Clone itu membangun rumah kembar beserta kunci barunya: ada biayanya. Copy itu fotokopi murah, khusus data kecil di meja seperti angka.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_clone`.

| Nama | Isi |
| --- | --- |
| `01_clone` | Rumah kembar: dua-duanya bisa dipakai |
| `02_salinan_mandiri` | Mengubah salinan tidak mengubah aslinya |
| `03_alamat_beda` | Hasil clone tinggal di rak gudang yang lain |
| `04_biaya_clone` | Mengukur waktu move dan clone untuk teks 100 MB |
| `05_jenis_copy` | Jenis yang otomatis disalin (Copy) |
| `06_copy_ke_fungsi` | Angka dikirim ke fungsi tetap bisa dipakai |
| `07_clone_di_loop` | Clone di tiap putaran loop |
| `08_clone_angka` | `.clone()` di angka sama saja dengan menyalin |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0382_tuple_berisi_string.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0382_tuple_berisi_string.rs` | Tuple berisi String ikut pindah | Clone tuple-nya |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
