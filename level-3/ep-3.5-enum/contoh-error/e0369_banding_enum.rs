// SENGAJA ERROR (E0369): membandingkan enum dengan ==.
enum Bayar {
    Tunai,
    Transfer,
    Qris,
}

fn main() {
    let alfira = Bayar::Tunai;
    if alfira == Bayar::Tunai {
        println!("Tunai");
    }
}
