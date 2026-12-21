// SENGAJA ERROR (E0106): fungsi mengembalikan pinjaman ke variabel lokal.
fn buat_salam() -> &String {
    let salam = String::from("Selamat pagi");
    &salam // kembalikan pinjaman ke salam
}

fn main() {
    let s = buat_salam();
    println!("{s}");
}
