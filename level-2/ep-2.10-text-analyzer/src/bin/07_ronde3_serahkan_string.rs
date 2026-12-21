// Ronde 3 beres: serahkan String
fn kecilkan(kata: &str) -> String {
    kata.to_lowercase() // serahkan kepemilikannya
}

fn main() {
    println!("{}", kecilkan("RUST"));
}
