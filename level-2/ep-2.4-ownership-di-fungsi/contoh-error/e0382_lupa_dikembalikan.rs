// SENGAJA ERROR (E0382): fungsi tidak mengembalikan kunci.
fn hitung_huruf(teks: String) -> usize {
    teks.len()
}

fn main() {
    let kalimat = String::from("Rust itu seru");
    let n = hitung_huruf(kalimat);
    println!("{kalimat} punya {n} byte");
}
