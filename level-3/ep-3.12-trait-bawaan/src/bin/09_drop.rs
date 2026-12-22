// Impl Drop: pesan saat menu diturunkan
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

impl Drop for Menu {
    fn drop(&mut self) {
        println!("{} diturunkan dari papan", self.nama);
    }
}

fn main() {
    let soto = Menu {
        nama: String::from("Soto"),
        harga: 15000,
    };
    println!("Menu hari ini: {}", soto.nama);
}
