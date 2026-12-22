// SENGAJA ERROR (E0597): pinjaman dipakai setelah bukunya di-drop.
fn main() {
    let r;
    {
        let buku = String::from("Kisah Lombok I");
        r = &buku; // pinjam buku di dalam ruangan
    } // buku di-drop di sini
    println!("{r}");
}
