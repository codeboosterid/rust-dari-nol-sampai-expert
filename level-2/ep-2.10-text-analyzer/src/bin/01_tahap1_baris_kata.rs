// Tahap 1: hitung baris dan kata
fn hitung_baris(teks: &str) -> usize {
    teks.lines().count() // potong per baris, lalu hitung
}

fn hitung_kata(teks: &str) -> usize {
    teks.split_whitespace().count() // potong per kata, lalu hitung
}

fn main() {
    let teks = "Rust itu cepat dan aman.\nBelajar Rust di kafé sambil ngopi.";
    println!("Baris: {}", hitung_baris(teks));
    println!("Kata : {}", hitung_kata(teks));
}
