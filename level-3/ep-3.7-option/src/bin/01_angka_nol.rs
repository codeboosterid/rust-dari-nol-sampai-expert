// Menu tidak ada dianggap 0: total jadi salah tanpa ketahuan
fn cari_harga(menu: &str) -> u32 {
    match menu {
        "Soto" => 15000,
        "Es teh" => 5000,
        _ => 0, // tidak ada di menu? anggap 0
    }
}

fn main() {
    let total = cari_harga("Soto") + cari_harga("Rendang");
    println!("Total: Rp{}", total);
}
