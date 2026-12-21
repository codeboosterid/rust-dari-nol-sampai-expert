// Aman: dijual setelah pinjaman terakhir dipakai
fn main() {
    let buku = String::from("Laskar Pelangi");
    let andi = &buku;
    println!("Andi baca {andi}"); // pinjaman terakhir dipakai di sini
    let pembeli = buku; // aman: tidak ada yang meminjam lagi
    println!("{pembeli}");
}
