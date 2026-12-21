# Ep 1.5: Tuple dan array

Tuple itu kotak bento: tiap sekat boleh beda isi. Array itu rak telur: semua lubangnya sejenis dan jumlahnya tetap.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_tuple`.

| Nama | Isi |
| --- | --- |
| `01_tuple` | Bento tiga sekat dan cara membuka tiap sekat |
| `02_tuple_mut` | Mengganti isi satu sekat |
| `03_bongkar_tuple` | Membongkar tuple jadi variabel, `_` untuk mengabaikan |
| `04_array` | Rak lima lubang: akses, panjang, cetak semua |
| `05_array_lanjut` | `[0; 5]`, mengganti isi, dan membongkar array |
| `06_unit` | Tuple kosong `()` alias unit |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0609_sekat_tidak_ada.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0609_sekat_tidak_ada.rs` | Membuka sekat ke-3 yang tidak ada | Pakai `.0` sampai `.2` |
| `lint_index_kelewat.rs` | Mengambil lubang ke-5 dari rak 3 lubang | Pakai index 0 sampai 2 |
| `e0308_array_campur.rs` | Array berisi angka dan teks | Samakan jenisnya, atau pakai tuple |
| `e0608_tuple_kurung_siku.rs` | Tuple dibuka pakai `[0]` | Pakai `.0` |
| `e0308_unit_ke_angka.rs` | Hasil `println!` disimpan sebagai angka | Hasilnya `()`, bukan angka |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
