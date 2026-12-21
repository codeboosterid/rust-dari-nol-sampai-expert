// Fungsi menyerahkan String, bukan pinjaman
fn buat_salam() -> String {
    let salam = String::from("Selamat pagi");
    salam // serahkan kuncinya, bukan catatannya
}

fn main() {
    let s = buat_salam();
    println!("{s}");
}
