// SENGAJA ERROR (E0507): mengambil isi pinjaman jadi milik sendiri.
fn main() {
    let buku = String::from("Laskar Pelangi");
    let r = &buku;
    let milikku = *r; // mau mengambil buku dari pinjaman
    println!("{milikku}");
}
