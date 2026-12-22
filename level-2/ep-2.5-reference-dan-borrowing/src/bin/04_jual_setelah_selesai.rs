// Aman: dijual setelah pinjaman terakhir dipakai
fn main() {
    let buku = String::from("Kisah Lombok I");
    let rian = &buku;
    println!("Rian baca {rian}"); // pinjaman terakhir dipakai di sini
    let pembeli = buku; // aman: tidak ada yang meminjam lagi
    println!("{pembeli}");
}
