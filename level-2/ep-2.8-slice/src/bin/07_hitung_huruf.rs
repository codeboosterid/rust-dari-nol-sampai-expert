// Byte dan huruf itu beda
fn main() {
    let s = String::from("kopi☕");
    println!("{} byte", s.len());
    println!("{} huruf", s.chars().count()); // hitung per huruf
}
