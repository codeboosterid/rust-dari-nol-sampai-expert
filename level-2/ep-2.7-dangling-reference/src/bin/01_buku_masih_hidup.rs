// Aman: buku hidup lebih lama dari pinjamannya
fn main() {
    let buku = String::from("Laskar Pelangi");
    let r;
    {
        r = &buku; // pinjam di dalam ruangan
    }
    println!("{r}"); // aman: buku masih hidup
}
