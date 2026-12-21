# Ep 0.3: Cargo dan Hello World

Cargo itu asisten proyekmu: bikin folder, compile, menjalankan, sampai merapikan kode, cukup dengan satu perintah.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_halo_cargo`.

| Nama | Isi |
| --- | --- |
| `01_halo_cargo` | Hello World dengan tiga jenis komentar |
| `02_belum_rapi` | Kode yang jalan tapi berantakan. Coba `cargo fmt`, lalu lihat bedanya |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/salah_ketik_prinln.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `salah_ketik_prinln.rs` | Salah ketik nama macro `prinln!` | Tulis `println!` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
