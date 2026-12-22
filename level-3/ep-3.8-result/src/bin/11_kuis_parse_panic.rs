// Kuis: sengaja panic, teks bukan angka
fn main() {
    let uang: u32 = "lima ribu".parse().unwrap();
    println!("Rp{}", uang);
}
