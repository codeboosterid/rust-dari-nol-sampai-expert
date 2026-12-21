// SENGAJA ERROR (E0382): memakai variabel setelah drop.
fn main() {
    let rumah = String::from("Jl. Melati 5");
    drop(rumah); // kembalikan lebih awal
    println!("{rumah}");
}
