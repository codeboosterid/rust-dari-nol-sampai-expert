// Project Ep 2.10 dirapikan jadi struct Laporan
struct Laporan {
    baris: usize,
    kata: usize,
    karakter: usize,
}

fn analisis(teks: &str) -> Laporan {
    Laporan {
        baris: teks.lines().count(),
        kata: teks.split_whitespace().count(),
        karakter: teks.chars().count(),
    }
}

fn main() {
    let l = analisis("Rust itu cepat.\nBelajar di kafé.");
    println!("Baris: {}, kata: {}", l.baris, l.kata);
    println!("Karakter: {}", l.karakter);
}
