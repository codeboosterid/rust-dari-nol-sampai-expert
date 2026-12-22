// Membongkar isian varian di match
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn keterangan(cara: &Bayar) -> String {
    match cara {
        Bayar::Tunai => String::from("Bayar tunai"),
        Bayar::Transfer(bank) => format!("Transfer dari {}", bank),
        Bayar::Qris { kode, nominal } => format!("QRIS {} Rp{}", kode, nominal),
    }
}

fn main() {
    let faiz = Bayar::Transfer(String::from("BRI"));
    let nova = Bayar::Qris {
        kode: String::from("QR-0812"),
        nominal: 35000,
    };
    println!("{}", keterangan(&Bayar::Tunai));
    println!("{}", keterangan(&faiz));
    println!("{}", keterangan(&nova));
}
