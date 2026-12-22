// SENGAJA ERROR (E0308): kuis: Result dipakai seperti u32.
fn kembalian(total: u32, bayar: u32) -> Result<u32, String> {
    if bayar < total {
        Err(format!("uang kurang Rp{}", total - bayar))
    } else {
        Ok(bayar - total)
    }
}

fn main() {
    let k: u32 = kembalian(20000, 25000);
    println!("Rp{}", k);
}
