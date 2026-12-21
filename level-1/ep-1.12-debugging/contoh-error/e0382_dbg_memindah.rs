// SENGAJA ERROR (E0382): dbg!(nama) memindahkan String.
fn main() {
    let nama = String::from("Faiz");
    dbg!(nama);
    println!("Halo, {nama}");
}
