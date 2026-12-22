// Membandingkan String dengan &str
fn main() {
    let nama = String::from("ALFIRA");
    let kecil = nama.to_lowercase(); // String baru
    println!("{}", nama == "ALFIRA"); // String == &str
    println!("{}", kecil == "alfira");
    println!("{nama} {kecil}");
}
