// SENGAJA ERROR (E0599): varian yang tidak ada (Tranfer).
enum Bayar {
    Tunai,
    Transfer,
    Qris,
}

fn main() {
    let faiz = Bayar::Tranfer;
}
