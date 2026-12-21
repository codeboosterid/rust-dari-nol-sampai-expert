// Memecah kalimat jadi kata
fn main() {
    let kalimat = String::from("Rust  itu   seru");
    for kata in kalimat.split_whitespace() {
        println!("[{kata}]"); // kata: &str, potongan kalimat
    }
}
