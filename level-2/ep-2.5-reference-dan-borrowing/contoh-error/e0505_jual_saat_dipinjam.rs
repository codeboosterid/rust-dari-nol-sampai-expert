// SENGAJA ERROR (E0505): buku dijual saat masih dipinjam.
fn main() {
    let buku = String::from("Laskar Pelangi");
    let andi = &buku; // Andi masih meminjam
    let pembeli = buku; // perpustakaan menjual bukunya
    println!("Andi baca {andi}");
    println!("{pembeli}");
}
