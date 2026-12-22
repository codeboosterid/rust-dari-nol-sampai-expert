// SENGAJA ERROR (E0308): literal dikirim ke parameter &String.
fn sapa(nama: &String) {
    println!("Halo, {nama}!");
}

fn main() {
    sapa("Alfira");
}
