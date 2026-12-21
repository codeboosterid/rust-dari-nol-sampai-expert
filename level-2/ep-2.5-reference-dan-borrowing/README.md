# Ep 2.5: Reference dan borrowing

Borrowing (`&`) itu seperti meminjam buku perpustakaan: boleh dibaca banyak orang sekaligus, dan pemiliknya tetap perpustakaan.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_pinjam`.

| Nama | Isi |
| --- | --- |
| `01_pinjam` | Fungsi cukup meminjam, kunci tidak pindah |
| `02_banyak_peminjam` | Banyak peminjam sekaligus |
| `03_deref` | `*` membuka catatan pinjaman dan mengambil isinya |
| `04_jual_setelah_selesai` | Aman: dijual setelah pinjaman terakhir dipakai |
| `05_println_meminjam` | `println!` hanya meminjam |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0596_mencoret_pinjaman.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0596_mencoret_pinjaman.rs` | Mengubah buku pinjaman biasa | Pakai `&mut` (Ep 2.6) |
| `e0308_lupa_ampersand.rs` | Lupa `&` saat memanggil | Tulis `hitung_huruf(&kalimat)` |
| `e0507_ambil_dari_pinjaman.rs` | Mengambil isi pinjaman jadi milik sendiri | Clone, atau cukup pinjam |
| `e0505_jual_saat_dipinjam.rs` | Buku dijual saat masih dipinjam | Selesaikan pinjamannya dulu |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
