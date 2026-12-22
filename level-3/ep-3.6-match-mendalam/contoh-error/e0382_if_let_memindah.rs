// SENGAJA ERROR (E0382): if let tanpa & memindah isinya.
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn main() {
    let faiz = Bayar::Transfer(String::from("BRI"));
    if let Bayar::Transfer(bank) = faiz {
        println!("Cek mutasi {}", bank);
    }
    if let Bayar::Transfer(bank) = &faiz {
        println!("Cek lagi {}", bank);
    }
}
