// SENGAJA ERROR (E0515): menambal dengan 'static.
fn buat_salam() -> &'static String {
    let salam = String::from("Selamat pagi");
    &salam
}

fn main() {
    let s = buat_salam();
    println!("{s}");
}
