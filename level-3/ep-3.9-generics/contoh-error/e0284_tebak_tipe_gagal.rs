// SENGAJA ERROR (E0284): compiler tidak tahu parse ke tipe apa.
fn main() {
    let uang = "20000".parse().unwrap();
    println!("Rp{}", uang);
}
