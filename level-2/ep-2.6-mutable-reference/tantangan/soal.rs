// Lolos atau ditolak? Tebak dulu, baru jalankan.
// `lihat` meminjam `belanja`, lalu `belanja` ditambah susu, lalu `lihat` dicetak. Kenapa ditolak?
// Petunjuk: `push_str` diam-diam minta pulpen.
// Perbaiki tanpa clone, cukup ubah urutan.
// Bonus: tulis fungsi `kosongkan` yang meminjam pulpen lalu mengosongkan teks.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn main() {
    let mut belanja = String::from("telur");
    let lihat = &belanja;
    belanja.push_str(", susu");
    println!("{lihat}");
}
