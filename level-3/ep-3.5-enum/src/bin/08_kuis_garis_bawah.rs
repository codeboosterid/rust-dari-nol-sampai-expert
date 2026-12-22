// Kuis: _ menangkap sisa posisi
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn biaya_admin(cara: &Bayar) -> u32 {
    match cara {
        Bayar::Transfer(_) => 2500,
        _ => 0,
    }
}

fn main() {
    println!("Rp{}", biaya_admin(&Bayar::Tunai));
}
