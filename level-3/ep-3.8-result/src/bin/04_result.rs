// Versi bawaan Rust: Result<u32, String>
fn kembalian(total: u32, bayar: u32) -> Result<u32, String> {
    if bayar < total {
        Err(format!("uang kurang Rp{}", total - bayar))
    } else {
        Ok(bayar - total)
    }
}

fn main() {
    for bayar in [25000, 18000] {
        match kembalian(20000, bayar) {
            Ok(k) => println!("Kembalian Rp{}", k),
            Err(alasan) => println!("Gagal: {}", alasan),
        }
    }
}
