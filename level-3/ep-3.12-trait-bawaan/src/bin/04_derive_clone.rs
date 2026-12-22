// Derive Clone
#[derive(Debug, Clone)]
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
    let mut soto_besar = soto.clone();
    soto_besar.harga = 17000;
    println!("{:?}", soto);
    println!("{:?}", soto_besar);
}
