// Langkah 2: jual mengembalikan Result<u32, GagalJual>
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

    fn jual(&mut self, jumlah: u32) -> Result<u32, GagalJual> {
        if jumlah > self.stok {
            return Err(GagalJual::StokKurang(self.stok));
        }
        self.stok -= jumlah;
        Ok(self.harga * jumlah)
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

enum GagalJual {
    StokKurang(u32),
}

impl fmt::Display for GagalJual {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GagalJual::StokKurang(sisa) => write!(f, "stok tinggal {}", sisa),
        }
    }
}

fn main() {
    let mut bakso = Barang::baru("Bakso", Jenis::Makanan, 15000, 5);
    let teh = Barang::baru("Es teh", Jenis::Minuman, 5000, 20);
    for jumlah in [2, 9] {
        match bakso.jual(jumlah) {
            Ok(total) => println!("Bakso x{}: Rp{}", jumlah, total),
            Err(e) => println!("Bakso x{}: gagal, {}", jumlah, e),
        }
    }
    println!("{}", bakso);
    println!("{}", teh);
}
