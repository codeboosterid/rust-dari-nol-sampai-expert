// Ronde 1 beres: cukup pinjam
fn hitung_kata(teks: &str) -> usize {
    teks.split_whitespace().count()
}

fn main() {
    let teks = String::from("Rust itu seru");
    let n = hitung_kata(&teks); // cukup pinjam
    println!("{n} kata dalam: {teks}");
}
