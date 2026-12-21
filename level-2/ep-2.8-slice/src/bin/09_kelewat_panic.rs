// Sengaja panic: memotong melewati ujung teks
fn main() {
    let s = String::from("Rust");
    let potong = &s[0..10];
    println!("{potong}");
}
