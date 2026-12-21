// SENGAJA ERROR (E0308): lupa & saat memanggil.
fn hitung_huruf(teks: &String) -> usize {
    teks.len()
}

fn main() {
    let kalimat = String::from("Rust itu seru");
    let n = hitung_huruf(kalimat);
    println!("{n}");
}
