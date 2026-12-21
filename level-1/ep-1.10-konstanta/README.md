# Ep 1.10: Konstanta

Konstanta itu seperti papan harga yang dipaku di dinding toko: ditulis sekali, dipakai di mana saja, dan tidak bisa diganti saat toko buka.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_angka_ajaib`.

| Nama | Isi |
| --- | --- |
| `01_angka_ajaib` | Angka 11 tersebar tanpa nama |
| `02_const_dasar` | `const` dengan nama yang jelas |
| `03_const_dihitung` | Konstanta dihitung saat compile |
| `04_nama_const_warning` | Jalan, tapi compiler minta nama huruf besar |
| `05_static` | `static` untuk nama toko |
| `06_type_alias` | `type Rupiah = i64` |
| `07_kode_mati_warning` | Fungsi tidak dipakai: compiler mengingatkan |
| `08_allow_dead_code` | Membungkam peringatan dengan `#[allow(dead_code)]` |
| `09_mode_debug_release` | Cek mode debug atau release. Coba juga dengan `--release` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/const_tanpa_jenis.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `const_tanpa_jenis.rs` | `const` wajib ditulis jenisnya | Tulis `const PPN_PERSEN: i64 = 11;` |
| `e0070_ubah_const.rs` | Mengganti isi konstanta | Pakai `let mut` kalau nilainya memang berubah |
| `e0435_const_dari_variabel.rs` | `const` dihitung dari variabel biasa | Pakai `let`, atau isi dengan nilai tetap |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
