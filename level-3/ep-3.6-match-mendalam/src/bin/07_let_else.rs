// let else: keluar lebih awal kalau tidak cocok
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn kode_qris(cara: &Bayar) -> String {
    let Bayar::Qris { kode, .. } = cara else {
        return String::from("bukan QRIS");
    };
    format!("kode {}", kode)
}

fn main() {
    let nova = Bayar::Qris {
        kode: String::from("QR-0812"),
        nominal: 60000,
    };
    println!("Nova: {}", kode_qris(&nova));
    println!("Alfira: {}", kode_qris(&Bayar::Tunai));
}
