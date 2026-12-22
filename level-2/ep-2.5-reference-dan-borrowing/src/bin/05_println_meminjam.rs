// println! hanya meminjam
fn main() {
    let nama = String::from("Alfira");
    println!("{nama}"); // println hanya meminjam
    println!("{nama}"); // jadi nama masih ada
    let pindah = nama; // ini baru memindah kunci
    println!("{pindah}");
}
