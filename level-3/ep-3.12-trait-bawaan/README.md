# Ep 3.12: Trait bawaan

Trait bawaan itu seperti label SNI: syaratnya sudah ditetapkan dan dikenal semua orang. `#[derive]` adalah mesin fotokopi pembuat kode yang menuliskan impl-nya untukmu.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_angka_bisa_dicetak`.

| Nama | Isi |
| --- | --- |
| `01_angka_bisa_dicetak` | Angka langsung bisa dicetak dengan `{}` |
| `02_display` | Impl Display sendiri untuk `Menu` |
| `03_derive_debug` | Derive Debug di samping Display |
| `04_derive_clone` | Derive Clone |
| `05_derive_copy` | Copy untuk `Harga(u32)` |
| `06_derive_partialeq` | Derive PartialEq supaya bisa `==` |
| `07_derive_partialord` | Derive PartialOrd supaya bisa `<` |
| `08_derive_default` | Derive Default: formulir berisi nilai bawaan |
| `09_drop` | Impl Drop: pesan saat menu diturunkan |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0277_belum_display.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0277_belum_display.rs` | Struct dicetak dengan `{}` tanpa Display | Tulis `impl fmt::Display` |
| `e0204_copy_berisi_string.rs` | Copy untuk struct berisi String | Pakai Clone saja |
| `e0369_banding_tanpa_partialeq.rs` | Membandingkan Menu dengan `==` | Derive PartialEq |
| `e0184_copy_dan_drop.rs` | Copy dan Drop di tipe yang sama | Pilih salah satu |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
