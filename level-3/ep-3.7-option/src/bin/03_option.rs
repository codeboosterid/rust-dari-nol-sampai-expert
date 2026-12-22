// Versi bawaan Rust: Option<u32>
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => Some(15000),
        "Es teh" => Some(5000),
        _ => None,
    }
}

fn main() {
    for menu in ["Soto", "Rendang"] {
        match cari_harga(menu) {
            Some(harga) => println!("{}: Rp{}", menu, harga),
            None => println!("{}: tidak ada di menu", menu),
        }
    }
}
