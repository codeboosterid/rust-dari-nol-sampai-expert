// Kotak buatan sendiri dari enum
// kotak buatan sendiri: berisi atau kosong
enum Kotak {
    Isi(u32),
    Kosong,
}

fn cari_harga(menu: &str) -> Kotak {
    match menu {
        "Soto" => Kotak::Isi(15000),
        "Es teh" => Kotak::Isi(5000),
        _ => Kotak::Kosong,
    }
}

fn main() {
    for menu in ["Soto", "Rendang"] {
        match cari_harga(menu) {
            Kotak::Isi(harga) => println!("{}: Rp{}", menu, harga),
            Kotak::Kosong => println!("{}: tidak ada di menu", menu),
        }
    }
}
