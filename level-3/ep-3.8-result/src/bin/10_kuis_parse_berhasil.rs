// Kuis: parse yang berhasil
fn main() {
    let uang: u32 = "5000".parse().unwrap_or(0);
    println!("Rp{}", uang);
}
