// Dengan Option: gagal tapi tanpa keterangan
fn kembalian(total: u32, bayar: u32) -> Option<u32> {
    if bayar < total {
        None // kenapa? tidak ada keterangan
    } else {
        Some(bayar - total)
    }
}

fn main() {
    println!("{:?}", kembalian(20000, 25000));
    println!("{:?}", kembalian(20000, 18000));
}
