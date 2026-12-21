# Ep 2.2: Aturan ownership dan move

Ownership itu seperti satu kunci rumah: hanya satu pemilik. Kalau kuncinya dipindah, pemilik lama tidak bisa masuk lagi.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_move`.

| Nama | Isi |
| --- | --- |
| `01_move` | Kunci pindah dari `rumah1` ke `rumah2` |
| `02_ganti_isi` | Isi baru masuk, rumah lama dibongkar |
| `03_isi_ulang` | Variabel yang kosong boleh diisi kunci baru |
| `04_angka_disalin` | Angka disalin, bukan dipindah |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0382_pakai_setelah_move.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0382_pakai_setelah_move.rs` | Memakai `rumah1` setelah kuncinya pindah | Pakai `rumah2`, atau clone (Ep 2.3) |
| `e0425_di_luar_scope.rs` | Memakai variabel setelah ruangannya selesai | Pindahkan `let` ke luar ruangan |
| `e0382_mungkin_pindah.rs` | Kunci mungkin pindah di dalam `if` | Jangan pakai lagi setelah cabang itu |
| `e0382_pindah_di_loop.rs` | Kunci pindah di putaran pertama | Pinjam atau clone (episode berikutnya) |
| `e0382_setelah_drop.rs` | Memakai variabel setelah `drop` | Pakai dulu, baru `drop` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
