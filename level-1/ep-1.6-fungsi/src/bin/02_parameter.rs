// Fungsi dengan parameter
fn main() {
    sapa("Faiz");
    sapa("Nova");
    cetak_luas(4, 5);
}

fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}

fn cetak_luas(panjang: i32, lebar: i32) {
    println!("Luas: {}", panjang * lebar);
}
