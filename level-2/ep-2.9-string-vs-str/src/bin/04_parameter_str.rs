// Parameter &str menerima dua-duanya
fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}

fn main() {
    let tamu = String::from("Budi Santoso");
    sapa("Sari"); // literal: &str
    sapa(&tamu); // &String otomatis jadi &str
    sapa(&tamu[..4]); // slice: &str
}
