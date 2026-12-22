// Sengaja panic: unwrap membuka paksa kotak kosong
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => Some(15000),
        "Es teh" => Some(5000),
        _ => None,
    }
}

fn main() {
    let soto = cari_harga("Soto").unwrap();
    println!("Soto: Rp{}", soto);
    let rendang = cari_harga("Rendang").unwrap();
    println!("Rendang: Rp{}", rendang);
}
