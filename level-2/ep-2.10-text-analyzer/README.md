# Ep 2.10: Project text analyzer

Project penutup Level 2: program yang membaca teks lalu melaporkan jumlah baris, kata, karakter, dan kata terpanjang. Semua aturan ownership dan borrowing dipakai di sini.

## Project utuh

Kode lengkapnya ada di [src/main.rs](src/main.rs). Jalankan dari folder ini:

```bash
cargo run < cerita.txt
cargo run < pantun.txt
```

Teks bisa juga diketik langsung: jalankan `cargo run`, ketik teksnya, lalu tekan Ctrl+D (Windows: Ctrl+Z lalu Enter).

## Langkah demi langkah

Jalankan dari folder ini, misalnya `cargo run --bin 01_tahap1_baris_kata`.

| Nama | Isi |
| --- | --- |
| `01_tahap1_baris_kata` | Tahap 1: hitung baris dan kata |
| `02_tahap2_karakter` | Tahap 2: hitung huruf, bukan byte |
| `03_tahap3_kata_terpanjang` | Tahap 3: kata terpanjang tanpa tanda baca |
| `04_tahap4_hitung_muncul` | Tahap 4: berapa kali sebuah kata muncul |
| `05_ronde1_cukup_pinjam` | Ronde 1 beres: cukup pinjam |
| `06_ronde2_salinan_sendiri` | Ronde 2 beres: bikin salinan sendiri |
| `07_ronde3_serahkan_string` | Ronde 3 beres: serahkan `String` |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0382_ronde1.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0382_ronde1.rs` | Ronde 1: fungsi mengambil kunci teks | Ganti parameter jadi `&str` |
| `e0502_ronde2.rs` | Ronde 2: teks diubah saat stabilo masih dipakai | Bikin salinan dengan `to_string()` |
| `e0515_ronde3.rs` | Ronde 3: mengembalikan pinjaman ke variabel lokal | Kembalikan `String` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
