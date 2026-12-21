// Variabel yang kosong boleh diisi kunci baru
fn main() {
    let mut a = String::from("Melati");
    let b = a; // a sekarang kosong
    a = String::from("Kenanga"); // a dapat kunci baru
    println!("a: {a}, b: {b}");
}
