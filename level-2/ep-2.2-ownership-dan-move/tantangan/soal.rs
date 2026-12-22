// Baris mana yang ditolak compiler, dan kenapa? Tebak dulu, baru jalankan.
// Lalu perbaiki tanpa clone, cukup ubah urutan barisnya.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn main() {
    let a = String::from("kopi");
    let b = a;
    let c = b;
    println!("{c}");
    println!("{b}");
}
