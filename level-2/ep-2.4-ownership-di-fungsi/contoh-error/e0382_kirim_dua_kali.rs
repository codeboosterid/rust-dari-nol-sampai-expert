// SENGAJA ERROR (E0382): mengirim kunci yang sama dua kali.
fn sapa(nama: String) {
    println!("Halo, {nama}!");
}

fn main() {
    let tamu = String::from("Alfira");
    sapa(tamu);
    sapa(tamu);
}
