# Ep 2.7: Dangling reference

Lifetime itu seperti masa berlaku kartu pinjam: kartunya tidak boleh dipakai setelah kedaluwarsa, apalagi kalau bukunya sudah tidak ada.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_buku_masih_hidup`.

| Nama | Isi |
| --- | --- |
| `01_buku_masih_hidup` | Aman: buku hidup lebih lama dari pinjamannya |
| `02_serahkan_kunci` | Fungsi menyerahkan String, bukan pinjaman |
| `03_kembalikan_pinjaman` | Mengembalikan pinjaman yang tadi diterima |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0597_buku_sudah_dibuang.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0597_buku_sudah_dibuang.rs` | Pinjaman dipakai setelah bukunya di-drop | Pindahkan buku ke luar ruangan |
| `e0106_pinjaman_dari_fungsi.rs` | Fungsi mengembalikan pinjaman ke variabel lokal | Kembalikan `String` |
| `e0505_drop_saat_dipinjam.rs` | Buku dibuang saat masih dipinjam | Selesaikan pinjamannya dulu |
| `e0515_static_bukan_solusi.rs` | Menambal dengan `'static` | Kembalikan `String` |
| `e0106_dua_kartu.rs` | Dua pinjaman masuk, compiler bingung yang mana keluar | Lifetime eksplisit (dibahas di Level 4) |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
