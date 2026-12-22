// Dua menu, soto lalu bakso, keduanya punya Drop. Cetak menunya, lalu warung tutup.
// Baris apa saja yang tercetak, dan urutannya bagaimana? Tebak dulu, baru jalankan.
// Bonus: jelaskan kenapa urutannya begitu.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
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
        println!("{} diturunkan", self.nama);
    }
}

fn main() {
    let soto = Menu {
        nama: String::from("Soto"),
        harga: 15000,
    };
    let bakso = Menu {
        nama: String::from("Bakso"),
        harga: 15000,
    };
    println!("Menu: {} dan {}", soto, bakso);
    println!("Warung tutup");
}
