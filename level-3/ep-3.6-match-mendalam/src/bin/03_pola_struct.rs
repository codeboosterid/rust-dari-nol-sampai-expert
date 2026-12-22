// Membongkar struct di pola
struct Pesanan {
    menu: String,
    porsi: u32,
}

fn cek(p: &Pesanan) {
    match p {
        Pesanan { porsi: 0, .. } => println!("Pesanan kosong"),
        Pesanan { menu, porsi: 1 } => println!("{} satu porsi", menu),
        Pesanan { menu, porsi } => println!("{} {} porsi", menu, porsi),
    }
}

fn pesanan(menu: &str, porsi: u32) -> Pesanan {
    Pesanan {
        menu: String::from(menu),
        porsi,
    }
}

fn main() {
    cek(&pesanan("Soto", 0));
    cek(&pesanan("Soto", 1));
    cek(&pesanan("Bakso", 3));
}
