// Rentang ..4, 9.., dan ..
fn main() {
    let s = String::from("Rust itu seru");
    println!("[{}]", &s[..4]); // dari awal
    println!("[{}]", &s[9..]); // sampai akhir
    println!("[{}]", &s[..]); // semuanya
}
