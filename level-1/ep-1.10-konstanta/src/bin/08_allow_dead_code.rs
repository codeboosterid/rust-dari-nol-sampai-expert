// Membungkam peringatan dengan #[allow(dead_code)]
fn main() {
    println!("Toko buka");
}

#[allow(dead_code)] // memo: sengaja belum dipakai
fn fitur_diskon() {
    println!("Diskon!");
}
