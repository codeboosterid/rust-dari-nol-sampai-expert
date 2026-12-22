// SENGAJA ERROR (E0505): buku dibuang saat masih dipinjam.
fn main() {
    let buku = String::from("Kisah Lombok I");
    let r = &buku;
    drop(buku); // buku dibuang
    println!("{r}");
}
