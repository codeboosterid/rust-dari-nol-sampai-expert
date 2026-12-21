// SENGAJA ERROR (E0308): titik koma di baris terakhir membuang hasilnya.
fn main() {
    println!("{}", luas(4, 5));
}

fn luas(panjang: i32, lebar: i32) -> i32 {
    panjang * lebar;
}
