// SENGAJA ERROR (E0061): fungsi butuh 2 argumen, diberi 1.
fn main() {
    cetak_luas(4);
}

fn cetak_luas(panjang: i32, lebar: i32) {
    println!("Luas: {}", panjang * lebar);
}
