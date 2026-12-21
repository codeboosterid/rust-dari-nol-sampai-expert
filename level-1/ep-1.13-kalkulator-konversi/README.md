# Ep 1.13: Project kalkulator konversi CLI

Project penutup Level 1: kalkulator suhu dan mata uang di terminal. Semua yang dipelajari 12 episode terakhir dipakai bareng.

## Project utuh

Kode lengkapnya ada di [src/main.rs](src/main.rs). Jalankan dari folder ini:

```bash
cargo run -- c-f 30
cargo run -- f-c 100
cargo run -- c-k -5
cargo run -- idr-usd 50000
cargo run -- usd-idr 25
cargo run -- tabel 20
cargo run -- x-y 5
cargo run
cargo run -- c-f tiga
```

Dua perintah terakhir sengaja salah: tanpa argumen keluar petunjuk pakai, dan `tiga` bukan angka sehingga program panic.

## Langkah demi langkah

Jalankan dari folder ini, misalnya `cargo run --bin 01_tahap1_suhu`.

| Nama | Isi |
| --- | --- |
| `01_tahap1_suhu` | Tahap 1: dua fungsi suhu, salah satunya masih ada bug |
| `02_tahap2_cari_bug` | Tahap 2: membongkar bug `f_ke_c` dengan `dbg!` |
| `03_tahap2_bug_diperbaiki` | Bug diperbaiki dengan kurung, plus Celsius ke Kelvin |
| `04_tahap3_uang` | Tahap 3: rupiah dan dolar dengan konstanta kurs |
| `05_tahap4_lihat_args` | Tahap 4: mengintip argumen terminal. Jalankan dengan `-- c-f 30` |
| `06_tahap4_args_kurang_panic` | Sengaja panic: argumen kurang. Jalankan dengan `-- c-f` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0277_f64_kali_bulat.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0277_f64_kali_bulat.rs` | `f64` dikali angka bulat | Tulis `9.0`, `5.0`, `32.0` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
