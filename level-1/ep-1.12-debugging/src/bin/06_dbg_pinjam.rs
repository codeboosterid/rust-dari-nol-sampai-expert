// dbg!(&nama): pinjam, jangan pindahkan
fn main() {
    let nama = String::from("Faiz");
    dbg!(&nama); // pinjam, jangan pindahkan
    println!("Halo, {nama}");
}
