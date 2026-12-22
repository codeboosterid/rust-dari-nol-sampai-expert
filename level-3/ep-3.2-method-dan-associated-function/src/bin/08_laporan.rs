// Laporan Ep 3.1 dengan dari_teks dan tampilkan
struct Laporan {
    baris: usize,
    kata: usize,
    karakter: usize,
}

impl Laporan {
    fn dari_teks(teks: &str) -> Self {
        Self {
            baris: teks.lines().count(),
            kata: teks.split_whitespace().count(),
            karakter: teks.chars().count(),
        }
    }

    fn tampilkan(&self) {
        println!("Baris: {}, kata: {}", self.baris, self.kata);
        println!("Karakter: {}", self.karakter);
    }
}

fn main() {
    let l = Laporan::dari_teks("Rust itu cepat.\nBelajar di kafé.");
    l.tampilkan();
}
