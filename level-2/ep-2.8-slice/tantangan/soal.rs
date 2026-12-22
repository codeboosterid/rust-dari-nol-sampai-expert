// Fungsi `kata_terakhir` masih mengembalikan seluruh kalimat.
// Lengkapi supaya hasilnya "seru". Uji juga dengan kalimat tanpa spasi.
// Bonus: tulis fungsi `terbesar` yang menerima slice angka.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
fn kata_terakhir(s: &String) -> &str {
    // TODO: kembalikan kata terakhir
    &s[..]
}

fn main() {
    let kalimat = String::from("Rust itu seru");
    println!("{}", kata_terakhir(&kalimat)); // harusnya: seru
}
