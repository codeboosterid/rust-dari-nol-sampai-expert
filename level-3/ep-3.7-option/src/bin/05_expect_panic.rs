// Sengaja panic: expect membuka paksa dengan catatan
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => Some(15000),
        "Es teh" => Some(5000),
        _ => None,
    }
}

fn main() {
    let rendang = cari_harga("Rendang").expect("Rendang belum ada di menu");
    println!("Rendang: Rp{}", rendang);
}
