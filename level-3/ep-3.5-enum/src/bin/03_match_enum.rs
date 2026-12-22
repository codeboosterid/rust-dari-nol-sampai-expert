// match untuk setiap posisi saklar
enum Bayar {
    Tunai,
    Transfer,
    Qris,
}

fn biaya_admin(cara: Bayar) -> u32 {
    match cara {
        Bayar::Tunai => 0,
        Bayar::Transfer => 2500,
        Bayar::Qris => 0,
    }
}

fn main() {
    println!("Alfira: Rp{}", biaya_admin(Bayar::Tunai));
    println!("Faiz: Rp{}", biaya_admin(Bayar::Transfer));
}
