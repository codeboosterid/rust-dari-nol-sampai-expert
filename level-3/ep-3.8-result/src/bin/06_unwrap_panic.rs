// Sengaja panic: unwrap pada paket gagal
fn main() {
    let uang: u32 = "20000".parse().unwrap();
    println!("Uang: Rp{}", uang);
    let lagi: u32 = "20rb".parse().unwrap();
    println!("Uang: Rp{}", lagi);
}
