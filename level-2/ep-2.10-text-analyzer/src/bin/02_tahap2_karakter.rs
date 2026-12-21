// Tahap 2: hitung huruf, bukan byte
fn hitung_karakter(teks: &str) -> usize {
    teks.chars().count() // hitung huruf, bukan byte
}

fn main() {
    let kata = "kafé";
    println!("karakter: {}", hitung_karakter(kata));
    println!("byte    : {}", kata.len());
}
