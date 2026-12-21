// Sengaja panic: memotong di tengah emoji
fn main() {
    let s = String::from("kopi☕");
    println!("{} byte", s.len());
    let potong = &s[0..5];
    println!("{potong}");
}
