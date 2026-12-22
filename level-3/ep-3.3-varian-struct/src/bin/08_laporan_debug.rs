// Laporan dicetak dengan {:#?}
#[derive(Debug)]
struct Laporan {
    baris: usize,
    kata: usize,
    karakter: usize,
}

fn main() {
    let teks = "Rust itu cepat.\nBelajar di kafé.";
    let l = Laporan {
        baris: teks.lines().count(),
        kata: teks.split_whitespace().count(),
        karakter: teks.chars().count(),
    };
    println!("{:#?}", l);
}
