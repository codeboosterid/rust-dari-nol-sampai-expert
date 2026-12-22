// SENGAJA ERROR (E0609): membaca isian varian dengan .0.
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn main() {
    let faiz = Bayar::Transfer(String::from("BRI"));
    println!("{}", faiz.0);
}
