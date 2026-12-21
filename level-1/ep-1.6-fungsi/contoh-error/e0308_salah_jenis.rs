// SENGAJA ERROR (E0308): angka dikirim ke parameter teks.
fn main() {
    sapa(25);
}

fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}
