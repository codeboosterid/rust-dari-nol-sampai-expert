// Kunci diserahkan ke sapa
fn sapa(nama: String) {
    println!("Halo, {nama}!");
} // nama di-drop di sini

fn main() {
    let tamu = String::from("Alfira");
    sapa(tamu); // kunci diserahkan ke sapa
}
