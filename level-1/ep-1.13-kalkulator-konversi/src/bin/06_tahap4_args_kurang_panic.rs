// Sengaja panic: argumen kurang. Jalankan dengan -- c-f
fn main() {
    let args: Vec<String> = std::env::args().collect();
    println!("jenis: {}", args[1]);
    println!("nilai: {}", args[2]);
}
