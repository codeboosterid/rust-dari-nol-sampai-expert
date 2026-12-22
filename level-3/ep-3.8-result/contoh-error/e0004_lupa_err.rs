// SENGAJA ERROR (E0004): match lupa cabang Err.
fn kembalian(total: u32, bayar: u32) -> Result<u32, String> {
    if bayar < total {
        Err(format!("uang kurang Rp{}", total - bayar))
    } else {
        Ok(bayar - total)
    }
}

fn main() {
    match kembalian(20000, 25000) {
        Ok(k) => println!("Kembalian Rp{}", k),
    }
}
