// SENGAJA ERROR (E0308): mengembalikan angka tanpa Some(...).
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => 15000,
        _ => None,
    }
}

fn main() {
    println!("{:?}", cari_harga("Soto"));
}
