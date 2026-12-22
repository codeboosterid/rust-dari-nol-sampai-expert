// match panjang untuk satu kasus saja
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn main() {
    let faiz = Bayar::Transfer(String::from("BRI"));
    match &faiz {
        Bayar::Transfer(bank) => {
            println!("Cek mutasi {}", bank)
        }
        _ => {}
    }
}
