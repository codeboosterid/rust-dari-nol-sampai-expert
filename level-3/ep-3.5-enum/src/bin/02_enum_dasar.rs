// Enum Bayar dengan tiga posisi
enum Bayar {
    Tunai,
    Transfer,
    Qris,
}

fn main() {
    let alfira = Bayar::Tunai;
    let faiz = Bayar::Transfer;
    let nova = Bayar::Qris;
}
