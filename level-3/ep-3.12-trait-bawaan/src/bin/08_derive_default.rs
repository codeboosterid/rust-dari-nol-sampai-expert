// Derive Default: formulir berisi nilai bawaan
#[derive(Debug, Default)]
struct Menu {
    nama: String,
    harga: u32,
}

use std::fmt;

impl fmt::Display for Menu {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} - Rp{}", self.nama, self.harga)
    }
}

fn main() {
    let kosong = Menu::default();
    println!("{:?}", kosong);
}
