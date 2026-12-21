// Bolak-balik &str dan String
fn main() {
    let a: String = String::from("kopi"); // &str -> String
    let b: String = "teh".to_string(); // &str -> String
    let c: &str = &a; // String -> &str (pinjam)
    let d: &str = a.as_str(); // String -> &str (pinjam)
    println!("{a} {b} {c} {d}");
}
