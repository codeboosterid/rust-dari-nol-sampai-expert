// SENGAJA ERROR (E0106): dua pinjaman masuk, compiler bingung yang mana keluar.
fn lebih_panjang(a: &String, b: &String) -> &String {
    if a.len() > b.len() { a } else { b }
}

fn main() {
    let x = String::from("kopi");
    let y = String::from("teh");
    println!("{}", lebih_panjang(&x, &y));
}
