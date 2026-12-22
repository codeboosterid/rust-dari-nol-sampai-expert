// Syarat tambahan if di cabang match
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn cashback(cara: Bayar) -> u32 {
    match cara {
        Bayar::Qris { nominal, .. } if nominal >= 50000 => nominal / 10,
        Bayar::Qris { .. } => 0,
        Bayar::Tunai | Bayar::Transfer(_) => 0,
    }
}

fn main() {
    let nova = Bayar::Qris {
        kode: String::from("QR-0812"),
        nominal: 60000,
    };
    let haura = Bayar::Qris {
        kode: String::from("QR-0815"),
        nominal: 35000,
    };
    println!("Nova: cashback Rp{}", cashback(nova));
    println!("Haura: cashback Rp{}", cashback(haura));
}
