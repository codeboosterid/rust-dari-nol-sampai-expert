// Paket buatan sendiri dari enum, gagal plus alasan
// paket buatan sendiri: sampai atau gagal + alasan
enum Hasil {
    Sampai(u32),
    Gagal(String),
}

fn kembalian(total: u32, bayar: u32) -> Hasil {
    if bayar < total {
        Hasil::Gagal(format!("uang kurang Rp{}", total - bayar))
    } else {
        Hasil::Sampai(bayar - total)
    }
}

fn main() {
    for bayar in [25000, 18000] {
        match kembalian(20000, bayar) {
            Hasil::Sampai(k) => println!("Kembalian Rp{}", k),
            Hasil::Gagal(alasan) => println!("Gagal: {}", alasan),
        }
    }
}
