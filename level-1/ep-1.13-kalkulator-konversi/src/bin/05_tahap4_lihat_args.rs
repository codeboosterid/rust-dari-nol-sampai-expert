// Tahap 4: mengintip argumen terminal. Jalankan dengan -- c-f 30
fn main() {
    let args: Vec<String> = std::env::args().collect();
    dbg!(&args);
}
