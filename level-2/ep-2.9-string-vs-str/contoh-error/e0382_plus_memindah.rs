// SENGAJA ERROR (E0382): + memindah teks di kiri.
fn main() {
    let sapaan = String::from("Halo");
    let nama = String::from("Sari");
    let kalimat = sapaan + ", " + &nama; // sapaan pindah!
    println!("{kalimat}");
    println!("{sapaan}");
}
