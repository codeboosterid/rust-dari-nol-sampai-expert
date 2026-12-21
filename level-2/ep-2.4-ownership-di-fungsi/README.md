# Ep 2.4: Ownership di fungsi

Mengirim String ke fungsi itu seperti menitipkan kunci ke kurir: kuncinya ikut dibawa, dan tidak kembali kalau tidak dikembalikan.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_dibuang_di_fungsi`.

| Nama | Isi |
| --- | --- |
| `01_dibuang_di_fungsi` | String dibongkar di akhir fungsi |
| `02_parameter_campur` | String pindah, angka disalin |
| `03_kirim_kunci` | Kunci diserahkan ke `sapa` |
| `04_angka_ke_fungsi` | Angka tetap bisa dipakai setelah dikirim |
| `05_fungsi_pabrik` | Fungsi membuat String lalu menyerahkan kuncinya |
| `06_titip_balik` | Kunci dititipkan lalu dikembalikan |
| `07_kembalikan_tuple` | Repot: kembalikan kunci plus hasil dalam tuple |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0382_setelah_dikirim.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0382_setelah_dikirim.rs` | Memakai `tamu` setelah dikirim ke fungsi | Kembalikan kuncinya, atau pinjam (Ep 2.5) |
| `e0382_kirim_dua_kali.rs` | Mengirim kunci yang sama dua kali | Clone dulu, atau pinjam |
| `e0382_lupa_dikembalikan.rs` | Fungsi tidak mengembalikan kunci | Kembalikan teksnya dalam tuple |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Lolos atau ditolak? Tebak dulu, baru jalankan.
