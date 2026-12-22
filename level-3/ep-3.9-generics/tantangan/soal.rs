// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Fungsi terbesar mencari harga yang lebih mahal, 15000 atau 12000.
// Kalau ditolak, baca bagian help, lalu ikuti saran compiler.
// Bonus: coba terbesar dengan angka desimal, dan dengan dua nama kue.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn terbesar<T>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", terbesar(15000, 12000));
}
