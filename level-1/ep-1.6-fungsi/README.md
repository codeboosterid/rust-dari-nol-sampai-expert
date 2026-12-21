# Ep 1.6: Fungsi

Fungsi itu seperti resep di dapur: ditulis sekali, dimasak berkali-kali. Bahannya parameter, masakannya nilai kembali.

## Contoh yang jalan

Jalankan dari folder ini, misalnya `cargo run --bin 01_fungsi_dasar`.

| Nama | Isi |
| --- | --- |
| `01_fungsi_dasar` | Bikin dan panggil fungsi `sapa` |
| `02_parameter` | Fungsi dengan parameter |
| `03_nilai_kembali` | Mengembalikan nilai, dengan dan tanpa `return` |
| `04_blok_ekspresi` | Blok `{}` juga menghasilkan nilai |
| `05_nama_fungsi_warning` | Jalan, tapi compiler mengingatkan soal nama fungsi |
| `06_tanpa_fungsi` | Rumus yang sama ditulis tiga kali |
| `07_pakai_fungsi` | Rumusnya dipindah ke fungsi, ditulis sekali |

## Contoh yang sengaja error

Isi folder `contoh-error/` memang ditolak compiler, supaya kamu bisa membaca pesannya sendiri.
Jalankan misalnya `rustc --edition 2024 contoh-error/e0061_kurang_argumen.rs`.

| File | Penyebab | Solusi |
| --- | --- | --- |
| `e0061_kurang_argumen.rs` | Fungsi butuh 2 argumen, diberi 1 | Kirim dua nilai |
| `e0308_salah_jenis.rs` | Angka dikirim ke parameter teks | Kirim teks: `sapa("Faiz")` |
| `e0308_titik_koma.rs` | Titik koma di baris terakhir membuang hasilnya | Hapus titik komanya |
| `e0308_lupa_panah.rs` | Lupa `-> i32` di fungsi | Tulis jenis hasilnya |
| `sintaks_let_bukan_ekspresi.rs` | `let` dipakai sebagai nilai | Tulis `let` di baris sendiri |

## Tantangan

Buka [tantangan/soal.rs](tantangan/soal.rs). Soalnya ada di komentar paling atas.
