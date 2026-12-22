// SENGAJA ERROR (E0004): match lupa cabang None.
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => Some(15000),
        "Es teh" => Some(5000),
        _ => None,
    }
}

fn main() {
    match cari_harga("Soto") {
        Some(harga) => println!("Soto: Rp{}", harga),
    }
}
