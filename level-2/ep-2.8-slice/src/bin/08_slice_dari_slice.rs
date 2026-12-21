// Slice dari slice
fn main() {
    let kalimat = String::from("Rust itu seru");
    let depan = &kalimat[..8]; // "Rust itu"
    let tengah = &depan[5..]; // slice dari slice
    println!("[{depan}] [{tengah}]");
}
