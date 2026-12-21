# Ep 1.8: Perulangan

Perulangan itu seperti lari keliling lintasan: putaran yang sama diulang sampai ada aba-aba berhenti.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_tanpa_loop`.

| Nama | Isi |
| --- | --- |
| `01_tanpa_loop` | Lima baris ditulis manual |
| `02_loop_break` | `loop` dan `break` |
| `03_loop_nilai` | `break` sambil membawa nilai |
| `04_while` | `while` selama stok masih ada |
| `05_for_range` | `for` dengan rentang `1..=5` |
| `06_range_beda` | Beda `1..5` dan `1..=5` |
| `07_for_array` | `for` di array, dan hitung mundur dengan `rev` |
| `08_kelewat_panic` | Sengaja panic: index loop kelewat satu |
| `09_continue` | Melewati putaran dengan `continue` |
| `10_label_loop` | Keluar dari loop bersarang dengan label |
| `11_rekursi` | Faktorial dengan rekursi |
| `12_rekursi_tanpa_henti` | Sengaja crash: rekursi lupa titik berhenti |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0384_stok_tanpa_mut.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0384_stok_tanpa_mut.rs` | Mengurangi stok tanpa `mut` | Tulis `let mut stok` |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
