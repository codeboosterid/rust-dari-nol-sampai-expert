# Ep 3.16: Project inventori toko mini

Project penutup Level 3: aplikasi inventori warung Ruslan. Struct dan enum untuk data barang, Result untuk penjualan, array untuk rak, dan trait untuk laporan.

## Project utuh

Kode lengkapnya ada di [src/main.rs](src/main.rs). Jalankan dari folder ini:

```bash
cargo run
```

## Langkah demi langkah

Jalankan dari folder ini, misalnya `cargo run --bin 01_langkah1_barang`.

| Nama | Isi |
| --- | --- |
| `01_langkah1_barang` | Langkah 1: struct `Barang` dan enum `Jenis`, plus Display |
| `02_langkah2_jual` | Langkah 2: `jual` mengembalikan `Result<u32, GagalJual>` |
| `03_langkah3_toko` | Langkah 3: `Toko` dengan rak tiga barang |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0308_lupa_ok.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0308_lupa_ok.rs` | `jual` mengembalikan angka tanpa `Ok` | Bungkus dengan `Ok(...)` |
| `e0004_match_kurang.rs` | Display GagalJual lupa satu varian | Tambah lengan `GagalJual::TidakAda` |
| `e0596_toko_tanpa_mut.rs` | Menjual dari toko yang tidak `mut` | Tulis `let mut toko` |
| `e0277_gagal_tanpa_display.rs` | GagalJual dicetak dengan `{}` tanpa Display | Tulis `impl fmt::Display for GagalJual` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
