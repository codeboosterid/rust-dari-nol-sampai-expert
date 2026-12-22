// SENGAJA ERROR (E0005): kuis: let Bayar::Transfer(..) = ... tanpa else.
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn main() {
    let alfira = Bayar::Tunai;
    let Bayar::Tunai = alfira;
}
