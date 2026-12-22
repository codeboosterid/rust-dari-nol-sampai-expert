// Ada pembeli yang memesan es teh, nol gelas. Apa yang tercetak? Dan apakah itu masuk akal untuk warung?
// Tebak dulu, baru jalankan.
// Bonus: tambah varian JumlahNol supaya jual nol ditolak. Perhatikan, compiler akan menunjukkan apa lagi yang wajib diubah.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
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
    TidakAda,
    StokKurang(u32),
}

impl fmt::Display for GagalJual {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            GagalJual::TidakAda => write!(f, "tidak dijual"),
            GagalJual::StokKurang(sisa) => write!(f, "stok tinggal {}", sisa),
        }
    }
}

struct Toko {
    rak: [Barang; 3],
}

impl Toko {
    fn jual(&mut self, nama: &str, jumlah: u32) -> Result<u32, GagalJual> {
        for barang in &mut self.rak {
            if barang.nama == nama {
                return barang.jual(jumlah);
            }
        }
        Err(GagalJual::TidakAda)
    }
}

fn main() {
    let mut toko = Toko {
        rak: [
            Barang::baru("Soto", Jenis::Makanan, 15000, 10),
            Barang::baru("Bakso", Jenis::Makanan, 15000, 5),
            Barang::baru("Es teh", Jenis::Minuman, 5000, 20),
        ],
    };
    for (nama, jumlah) in [("Es teh", 0)] {
        match toko.jual(nama, jumlah) {
            Ok(total) => println!("{} x{}: Rp{}", nama, jumlah, total),
            Err(e) => println!("{} x{}: gagal, {}", nama, jumlah, e),
        }
    }
}
