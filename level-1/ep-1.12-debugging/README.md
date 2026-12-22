# Ep 1.12: Debugging

`dbg!` itu seperti senter: kamu bisa mengintip isi program saat berjalan, tepat di baris yang kamu curigai.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_ada_bug`.

| Nama | Isi |
| --- | --- |
| `01_ada_bug` | Rata-rata yang salah: programnya jalan, hasilnya keliru |
| `02_dbg_dasar` | `dbg!` mencetak nilai beserta lokasi barisnya |
| `03_dbg_nilai` | `dbg!` mengembalikan nilainya, jadi bisa diselipkan di tengah hitungan |
| `04_dbg_loop` | `dbg!` di dalam loop membongkar bug-nya |
| `05_bug_diperbaiki` | Bug diperbaiki: loop mulai dari elemen pertama |
| `06_dbg_pinjam` | `dbg!(&nama)`: pinjam, jangan pindahkan |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0382_dbg_memindah.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0382_dbg_memindah.rs` | `dbg!(nama)` memindahkan String | Tulis `dbg!(&nama)` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Apa yang tercetak? Tebak dulu, baru jalankan.
