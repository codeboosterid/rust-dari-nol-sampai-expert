// Fungsi membuat String lalu menyerahkan kuncinya
fn buat_salam() -> String {
    let salam = String::from("Selamat pagi");
    salam // kunci diserahkan ke pemanggil
}

fn main() {
    let s = buat_salam();
    println!("{s}");
}
