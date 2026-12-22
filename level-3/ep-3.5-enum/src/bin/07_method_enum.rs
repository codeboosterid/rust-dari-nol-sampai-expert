// Method di blok impl enum
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

impl Bayar {
    fn biaya_admin(&self) -> u32 {
        match self {
            Bayar::Tunai => 0,
            Bayar::Transfer(_) => 2500,
            Bayar::Qris { .. } => 0,
        }
    }
}

fn main() {
    let faiz = Bayar::Transfer(String::from("BRI"));
    println!("Alfira: admin Rp{}", Bayar::Tunai.biaya_admin());
    println!("Faiz: admin Rp{}", faiz.biaya_admin());
}
