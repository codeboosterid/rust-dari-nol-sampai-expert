// SENGAJA ERROR (E0382): tuple berisi String ikut pindah.
fn main() {
    let data = (1, String::from("halo"));
    let data2 = data;
    println!("{data:?}");
    println!("{data2:?}");
}
