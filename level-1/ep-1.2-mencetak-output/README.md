# Ep 1.2: Mencetak output

`println!` itu seperti kartu undangan dengan bagian kosong: kurung kurawal `{}` diisi nilai saat dicetak.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_halo`.

| Nama | Isi |
| --- | --- |
| `01_halo` | `println!` dan `print!` |
| `02_interpolasi` | Mengisi `{}` dengan nama variabel atau nilai setelah koma |
| `03_posisional` | Kursi bernomor `{0}` `{1}` dan kursi bernama |
| `04_struk` | Rata kiri, rata kanan, dan lebar kolom |
| `05_desimal` | Angka desimal dan nol di depan |
| `06_debug` | Tampilan `{}` untuk pengguna dan `{:?}` untuk programmer |
| `07_kurawal` | Mencetak kurung kurawal asli dengan `{{` dan `}}` |
| `08_format` | `format!` membuat teks tanpa mencetaknya |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0423_lupa_seru.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0423_lupa_seru.rs` | Lupa tanda seru: `println` bukan fungsi biasa | Tulis `println!` |
| `format_ekspresi.rs` | Hitungan di dalam `{}` | Pakai `{}` kosong, hitungannya setelah koma |
| `format_kurang_argumen.rs` | Dua `{}` tapi cuma satu nilai | Tambah nilainya |
| `format_lebih_argumen.rs` | Nilai lebih banyak dari `{}` | Tambah `{}` atau buang nilainya |
| `e0277_cetak_array.rs` | Array tidak bisa dicetak dengan `{}` | Pakai `{:?}` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
