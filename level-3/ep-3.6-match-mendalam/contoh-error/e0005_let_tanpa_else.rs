// SENGAJA ERROR (E0005): let dengan pola yang bisa gagal.
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn kode_qris(cara: &Bayar) -> String {
    let Bayar::Qris { kode, .. } = cara;
    format!("kode {}", kode)
}

fn main() {
    println!("{}", kode_qris(&Bayar::Tunai));
}
