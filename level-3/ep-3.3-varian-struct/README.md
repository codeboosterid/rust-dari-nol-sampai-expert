# Ep 3.3: Varian struct

`#[derive(Debug)]` itu mesin fotokopi pembuat kode. Tuple struct seperti amplop berlabel: isinya sama-sama angka, tapi label `Rupiah` dan `Gram` tidak bisa tertukar. Unit-like struct seperti stempel LUNAS tanpa isian.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_derive_debug`.

| Nama | Isi |
| --- | --- |
| `01_derive_debug` | `#[derive(Debug)]` lalu cetak dengan `{:?}` |
| `02_debug_rapi` | Cetak rapi bersusun dengan `{:#?}` |
| `03_dbg_struct` | `dbg!` untuk struct |
| `04_angka_polos_tertukar` | Harga dan berat sama-sama `u64`: tertukar tanpa ketahuan |
| `05_tuple_struct` | Amplop `Rupiah` dan `Gram` dikirim ke tempat yang benar |
| `06_bongkar_tuple_struct` | Membongkar isi amplop dengan pola |
| `07_unit_struct` | Struct tanpa isian, ukurannya 0 byte |
| `08_laporan_debug` | Laporan dicetak dengan `{:#?}` |
| `09_kuis_titik_nol` | Kuis: membaca isi amplop dengan `.0` |
| `10_ukuran_amplop` | `Rupiah` sama besarnya dengan `u64` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0277_tanpa_debug.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0277_tanpa_debug.rs` | Mencetak struct dengan `{:?}` tanpa derive | Tambah `#[derive(Debug)]` |
| `e0308_amplop_tertukar.rs` | Amplop `Rupiah` dikirim ke parameter `Gram` | Kirim `berat`, bukan `harga` |
| `e0369_rupiah_ditambah.rs` | Dua `Rupiah` dijumlahkan dengan `+` | Jumlahkan isinya: `a.0 + b.0` (operator dibahas di Ep 3.13) |
| `e0277_field_tanpa_debug.rs` | Field `Rupiah` belum punya Debug | Derive Debug juga di `Rupiah` |
| `e0308_kuis_label_beda.rs` | Kuis: `Rupiah` dimasukkan ke `Gram` | Pakai label yang sesuai |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
