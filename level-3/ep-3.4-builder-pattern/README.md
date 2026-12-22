# Ep 3.4: Builder pattern

Builder itu seperti kertas pesanan warung: menu wajib ditulis, pilihan lain dicentang kalau perlu, yang tidak dicentang pakai standar warung, lalu `buat()` menyerahkan kertasnya ke dapur.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_banyak_argumen`.

| Nama | Isi |
| --- | --- |
| `01_banyak_argumen` | Pembuat dengan empat argumen: pedas dan porsi tertukar |
| `02_builder` | Builder dengan method chaining |
| `03_nilai_bawaan` | Yang tidak dicentang memakai nilai bawaan |
| `04_bertahap` | Builder diisi bertahap dengan `if` |
| `05_kuis_urutan_bebas` | Kuis: urutan centang boleh bebas |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0308_lupa_kembalikan_self.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0308_lupa_kembalikan_self.rs` | Method builder lupa mengembalikan `self` | Akhiri dengan `self` |
| `e0594_lupa_mut_self.rs` | Mengubah field tanpa `mut self` | Tulis `mut self` |
| `e0382_builder_dipakai_lagi.rs` | Builder dipakai lagi setelah `buat()` | Buat builder baru, atau `clone` dulu |
| `e0308_lupa_buat.rs` | Lupa memanggil `buat()` | Akhiri rantai dengan `.buat()` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
