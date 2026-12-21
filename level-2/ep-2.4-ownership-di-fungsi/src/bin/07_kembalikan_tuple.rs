// Repot: kembalikan kunci plus hasil dalam tuple
fn hitung_huruf(teks: String) -> (String, usize) {
    let n = teks.len();
    (teks, n) // kembalikan kunci + hasil
}

fn main() {
    let kalimat = String::from("Rust itu seru");
    let (kalimat, n) = hitung_huruf(kalimat);
    println!("{kalimat} punya {n} byte");
}
