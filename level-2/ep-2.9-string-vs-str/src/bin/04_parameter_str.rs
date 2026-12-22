// Parameter &str menerima dua-duanya
fn sapa(nama: &str) {
    println!("Halo, {nama}!");
}

fn main() {
    let tamu = String::from("Faiz dari Lombok");
    sapa("Alfira"); // literal: &str
    sapa(&tamu); // &String otomatis jadi &str
    sapa(&tamu[..4]); // slice: &str
}
