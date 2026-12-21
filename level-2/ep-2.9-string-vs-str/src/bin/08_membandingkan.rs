// Membandingkan String dengan &str
fn main() {
    let nama = String::from("SARI");
    let kecil = nama.to_lowercase(); // String baru
    println!("{}", nama == "SARI"); // String == &str
    println!("{}", kecil == "sari");
    println!("{nama} {kecil}");
}
