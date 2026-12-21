// Project Ep 2.10 dirapikan: tiga angka laporan jadi satu struct.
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
    let teks = "Rust itu cepat\nRust sangat aman!";
    let l = analisis(teks);
    println!("Baris: {}, kata: {}", l.baris, l.kata);
    println!("Karakter: {}", l.karakter);
}
