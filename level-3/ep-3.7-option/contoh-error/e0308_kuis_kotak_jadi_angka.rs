// SENGAJA ERROR (E0308): kuis: Option<u32> dipakai seperti u32.
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => Some(15000),
        "Es teh" => Some(5000),
        _ => None,
    }
}

fn main() {
    let harga: u32 = cari_harga("Soto");
    println!("Rp{}", harga);
}
