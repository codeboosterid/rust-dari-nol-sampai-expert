// Kuis: if let untuk varian tanpa isian
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn main() {
    let alfira = Bayar::Tunai;
    if let Bayar::Tunai = alfira {
        println!("Bayar di kasir");
    }
}
