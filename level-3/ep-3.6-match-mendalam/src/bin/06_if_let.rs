// Versi singkatnya: if let
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn main() {
    let faiz = Bayar::Transfer(String::from("BRI"));
    let alfira = Bayar::Tunai;
    if let Bayar::Transfer(bank) = &faiz {
        println!("Faiz: cek mutasi {}", bank);
    }
    if let Bayar::Transfer(bank) = &alfira {
        println!("Alfira: cek mutasi {}", bank);
    } else {
        println!("Alfira: tidak perlu cek mutasi");
    }
}
