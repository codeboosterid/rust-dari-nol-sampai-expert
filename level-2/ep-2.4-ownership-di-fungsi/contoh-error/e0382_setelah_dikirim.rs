// SENGAJA ERROR (E0382): memakai tamu setelah dikirim ke fungsi.
fn sapa(nama: String) {
    println!("Halo, {nama}!");
}

fn main() {
    let tamu = String::from("Alfira");
    sapa(tamu);
    println!("{tamu} sudah disapa");
}
