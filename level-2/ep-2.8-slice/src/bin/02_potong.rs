// Memotong teks dengan &kalimat[0..4]
fn main() {
    let kalimat = String::from("Rust itu seru");
    let awal = &kalimat[0..4]; // byte 0 sampai sebelum 4
    let akhir = &kalimat[9..13];
    println!("[{awal}] [{akhir}]");
}
