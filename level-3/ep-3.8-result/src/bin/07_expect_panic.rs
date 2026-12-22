// Sengaja panic: expect dengan catatan
fn main() {
    let uang: u32 = "20rb".parse().expect("uang harus angka");
    println!("Uang: Rp{}", uang);
}
