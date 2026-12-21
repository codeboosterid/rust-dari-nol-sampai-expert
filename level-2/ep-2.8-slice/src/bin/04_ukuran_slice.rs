// Ukuran String dan &str
fn main() {
    println!("String: {} byte", size_of::<String>());
    println!("&str  : {} byte", size_of::<&str>());
}
