// SENGAJA ERROR (E0369): menjumlahkan dua kotak tanpa dibuka.
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => Some(15000),
        "Es teh" => Some(5000),
        _ => None,
    }
}

fn main() {
    let total = cari_harga("Soto") + cari_harga("Rendang");
    println!("Total: Rp{}", total);
}
