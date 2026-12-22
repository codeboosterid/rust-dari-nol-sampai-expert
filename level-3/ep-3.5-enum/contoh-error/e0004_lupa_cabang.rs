// SENGAJA ERROR (E0004): match lupa satu posisi.
enum Bayar {
    Tunai,
    Transfer,
    Qris,
}

fn biaya_admin(cara: Bayar) -> u32 {
    match cara {
        Bayar::Tunai => 0,
        Bayar::Transfer => 2500,
    }
}

fn main() {
    println!("Admin: Rp{}", biaya_admin(Bayar::Qris));
}
