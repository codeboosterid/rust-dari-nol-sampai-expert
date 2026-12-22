// Derive Debug di samping Display
#[derive(Debug)]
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
    let soto = Menu {
        nama: String::from("Soto"),
        harga: 15000,
    };
    println!("{:?}", soto);
    println!("{:#?}", soto);
}
