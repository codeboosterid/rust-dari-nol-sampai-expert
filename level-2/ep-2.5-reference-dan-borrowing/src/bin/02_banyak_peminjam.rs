// Banyak peminjam sekaligus
fn main() {
    let buku = String::from("Laskar Pelangi");
    let andi = &buku; // peminjam pertama
    let sari = &buku; // peminjam kedua
    println!("Andi baca {andi}");
    println!("Sari baca {sari}");
    println!("Perpustakaan masih punya {buku}");
}
