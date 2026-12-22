// Lengkapi `hitung_kalimat`: hitung tanda `.`, `!`, dan `?` di dalam teks. Hasilnya harus 3.
// Lalu pasang ke laporan analyzer.
// Bonus: hitung rata-rata panjang kata (jumlah huruf dibagi jumlah kata, pakai `as f64`).
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
fn hitung_kalimat(teks: &str) -> usize {
    // TODO: hitung tanda . ! dan ? di dalam teks
    0
}

fn main() {
    let teks = "Rust itu seru. Kamu sudah coba? Ayo mulai!";
    println!("Kalimat: {}", hitung_kalimat(teks));
}
