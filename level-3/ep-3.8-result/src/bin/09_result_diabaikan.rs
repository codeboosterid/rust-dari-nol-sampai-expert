// Result diabaikan: jalan, tapi compiler mengingatkan
fn kembalian(total: u32, bayar: u32) -> Result<u32, String> {
    if bayar < total {
        Err(format!("uang kurang Rp{}", total - bayar))
    } else {
        Ok(bayar - total)
    }
}

fn main() {
    kembalian(20000, 18000);
    println!("Transaksi selesai");
}
