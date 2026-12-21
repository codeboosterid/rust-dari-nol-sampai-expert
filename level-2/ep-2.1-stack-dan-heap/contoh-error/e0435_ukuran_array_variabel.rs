// SENGAJA ERROR (E0435): ukuran array dari variabel biasa.
fn main() {
    let jumlah = 3;
    let kursi = [0; jumlah];
    println!("{:?}", kursi);
}
