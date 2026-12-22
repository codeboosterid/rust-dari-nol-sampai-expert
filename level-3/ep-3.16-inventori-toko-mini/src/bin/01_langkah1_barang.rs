// Langkah 1: struct Barang dan enum Jenis, plus Display
use std::fmt;

#[derive(Debug)]
enum Jenis {
    Makanan,
    Minuman,
}

struct Barang {
    nama: String,
    jenis: Jenis,
    harga: u32,
    stok: u32,
}

impl Barang {
    fn baru(nama: &str, jenis: Jenis, harga: u32, stok: u32) -> Barang {
        Barang {
            nama: String::from(nama),
            jenis,
            harga,
            stok,
        }
    }
}

impl fmt::Display for Barang {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} ({:?}) Rp{}, stok {}",
            self.nama, self.jenis, self.harga, self.stok
        )
    }
}

fn main() {
    let soto = Barang::baru("Soto", Jenis::Makanan, 15000, 10);
    let teh = Barang::baru("Es teh", Jenis::Minuman, 5000, 20);
    println!("{}", soto);
    println!("{}", teh);
}
