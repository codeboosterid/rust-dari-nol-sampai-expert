// SENGAJA ERROR (E0505): buku dijual saat masih dipinjam.
fn main() {
    let buku = String::from("Kisah Lombok I");
    let rian = &buku; // Rian masih meminjam
    let pembeli = buku; // perpustakaan menjual bukunya
    println!("Rian baca {rian}");
    println!("{pembeli}");
}
