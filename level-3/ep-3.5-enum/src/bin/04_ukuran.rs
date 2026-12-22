// Ukuran enum tanpa isian
use std::mem::size_of;

enum Bayar {
    Tunai,
    Transfer,
    Qris,
}

fn main() {
    println!("Bayar: {} byte", size_of::<Bayar>());
    println!("u32: {} byte", size_of::<u32>());
}
