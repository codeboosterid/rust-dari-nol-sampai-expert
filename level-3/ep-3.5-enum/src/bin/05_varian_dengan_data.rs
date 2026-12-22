// Varian tuple dan varian struct
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn main() {
    let alfira = Bayar::Tunai;
    let faiz = Bayar::Transfer(String::from("BRI"));
    let nova = Bayar::Qris {
        kode: String::from("QR-0812"),
        nominal: 35000,
    };
}
