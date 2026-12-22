// Banyak peminjam sekaligus
fn main() {
    let buku = String::from("Kisah Lombok I");
    let rian = &buku; // peminjam pertama
    let alfira = &buku; // peminjam kedua
    println!("Rian baca {rian}");
    println!("Alfira baca {alfira}");
    println!("Perpustakaan masih punya {buku}");
}
