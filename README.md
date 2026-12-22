# Rust dari Nol sampai Expert: kode video

Kode dari seri YouTube **Rust dari Nol sampai Expert** di channel
[CodeBooster Indonesia](https://www.youtube.com/@CodeBoosterIndonesia).
Semua contoh sudah dijalankan dengan **Rust 1.100.1** (edition 2024).

## Cara pakai

1. Pasang Rust lewat [rustup](https://rustup.rs).
2. Ambil kodenya:

   ```bash
   git clone https://github.com/codeboosterid/rust-dari-nol-sampai-expert.git
   ```

3. Masuk ke folder episodenya, lalu ikuti README di sana.

Tiap folder episode berisi:

- `src/bin/`: contoh yang jalan, urut sesuai video (`cargo run --bin 01_...`)
- `contoh-error/`: contoh yang sengaja ditolak compiler, untuk latihan membaca pesan error
- `tantangan/soal.rs`: tantangan di akhir video

## Daftar episode

| Episode | Topik | Folder |
| --- | --- | --- |
| Ep 0.1 | Kenapa Rust? | [level-0/ep-0.1-kenapa-rust](level-0/ep-0.1-kenapa-rust) |
| Ep 0.2 | Instal Rust dan VS Code | [level-0/ep-0.2-instal-rust](level-0/ep-0.2-instal-rust) |
| Ep 0.3 | Cargo dan Hello World | [level-0/ep-0.3-cargo-dan-hello-world](level-0/ep-0.3-cargo-dan-hello-world) |
| Ep 1.1 | Variabel dan mutability | [level-1/ep-1.1-variabel-dan-mutability](level-1/ep-1.1-variabel-dan-mutability) |
| Ep 1.2 | Mencetak output | [level-1/ep-1.2-mencetak-output](level-1/ep-1.2-mencetak-output) |
| Ep 1.3 | Angka | [level-1/ep-1.3-angka](level-1/ep-1.3-angka) |
| Ep 1.4 | Boolean dan karakter | [level-1/ep-1.4-boolean-dan-karakter](level-1/ep-1.4-boolean-dan-karakter) |
| Ep 1.5 | Tuple dan array | [level-1/ep-1.5-tuple-dan-array](level-1/ep-1.5-tuple-dan-array) |
| Ep 1.6 | Fungsi | [level-1/ep-1.6-fungsi](level-1/ep-1.6-fungsi) |
| Ep 1.7 | Percabangan | [level-1/ep-1.7-percabangan](level-1/ep-1.7-percabangan) |
| Ep 1.8 | Perulangan | [level-1/ep-1.8-perulangan](level-1/ep-1.8-perulangan) |
| Ep 1.9 | Pengantar match | [level-1/ep-1.9-pengantar-match](level-1/ep-1.9-pengantar-match) |
| Ep 1.10 | Konstanta | [level-1/ep-1.10-konstanta](level-1/ep-1.10-konstanta) |
| Ep 1.11 | Membaca error compiler | [level-1/ep-1.11-membaca-error-compiler](level-1/ep-1.11-membaca-error-compiler) |
| Ep 1.12 | Debugging | [level-1/ep-1.12-debugging](level-1/ep-1.12-debugging) |
| Ep 1.13 | Project kalkulator konversi CLI | [level-1/ep-1.13-kalkulator-konversi](level-1/ep-1.13-kalkulator-konversi) |
| Ep 2.1 | Stack dan heap | [level-2/ep-2.1-stack-dan-heap](level-2/ep-2.1-stack-dan-heap) |
| Ep 2.2 | Aturan ownership dan move | [level-2/ep-2.2-ownership-dan-move](level-2/ep-2.2-ownership-dan-move) |
| Ep 2.3 | Clone dan Copy | [level-2/ep-2.3-clone-dan-copy](level-2/ep-2.3-clone-dan-copy) |
| Ep 2.4 | Ownership di fungsi | [level-2/ep-2.4-ownership-di-fungsi](level-2/ep-2.4-ownership-di-fungsi) |
| Ep 2.5 | Reference dan borrowing | [level-2/ep-2.5-reference-dan-borrowing](level-2/ep-2.5-reference-dan-borrowing) |
| Ep 2.6 | Mutable reference | [level-2/ep-2.6-mutable-reference](level-2/ep-2.6-mutable-reference) |
| Ep 2.7 | Dangling reference | [level-2/ep-2.7-dangling-reference](level-2/ep-2.7-dangling-reference) |
| Ep 2.8 | Slice | [level-2/ep-2.8-slice](level-2/ep-2.8-slice) |
| Ep 2.9 | String vs &str | [level-2/ep-2.9-string-vs-str](level-2/ep-2.9-string-vs-str) |
| Ep 2.10 | Project text analyzer | [level-2/ep-2.10-text-analyzer](level-2/ep-2.10-text-analyzer) |
| Ep 3.1 | Struct | [level-3/ep-3.1-struct](level-3/ep-3.1-struct) |
| Ep 3.2 | Method dan associated function | [level-3/ep-3.2-method-dan-associated-function](level-3/ep-3.2-method-dan-associated-function) |
| Ep 3.3 | Varian struct | [level-3/ep-3.3-varian-struct](level-3/ep-3.3-varian-struct) |
| Ep 3.4 | Builder pattern | [level-3/ep-3.4-builder-pattern](level-3/ep-3.4-builder-pattern) |
| Ep 3.5 | Enum | [level-3/ep-3.5-enum](level-3/ep-3.5-enum) |
| Ep 3.6 | match mendalam | [level-3/ep-3.6-match-mendalam](level-3/ep-3.6-match-mendalam) |
| Ep 3.7 | Option | [level-3/ep-3.7-option](level-3/ep-3.7-option) |
| Ep 3.8 | Result | [level-3/ep-3.8-result](level-3/ep-3.8-result) |
| Ep 3.9 | Generics | [level-3/ep-3.9-generics](level-3/ep-3.9-generics) |
| Ep 3.10 | Trait dasar | [level-3/ep-3.10-trait-dasar](level-3/ep-3.10-trait-dasar) |
| Ep 3.11 | Trait bound | [level-3/ep-3.11-trait-bound](level-3/ep-3.11-trait-bound) |
| Ep 3.12 | Trait bawaan | [level-3/ep-3.12-trait-bawaan](level-3/ep-3.12-trait-bawaan) |
| Ep 3.13 | Operator overloading dan konversi | [level-3/ep-3.13-operator-overloading-dan-konversi](level-3/ep-3.13-operator-overloading-dan-konversi) |
| Ep 3.14 | Trait object | [level-3/ep-3.14-trait-object](level-3/ep-3.14-trait-object) |
| Ep 3.15 | Trait lanjutan | [level-3/ep-3.15-trait-lanjutan](level-3/ep-3.15-trait-lanjutan) |
| Ep 3.16 | Project inventori toko mini | [level-3/ep-3.16-inventori-toko-mini](level-3/ep-3.16-inventori-toko-mini) |

Level 4 menyusul.

## Bedanya dengan repo e-book

Repo ini berisi kode untuk **video**. Kode untuk e-book ada di
[belajar-rust-dari-nol](https://github.com/codeboosterid/belajar-rust-dari-nol).
