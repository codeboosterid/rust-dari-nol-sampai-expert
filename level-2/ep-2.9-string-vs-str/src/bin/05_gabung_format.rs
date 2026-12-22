// Menggabung teks dengan format!
fn main() {
    let sapaan = String::from("Halo");
    let nama = String::from("Alfira");
    let kalimat = format!("{sapaan}, {nama}!"); // tidak memindah apa pun
    println!("{kalimat}");
    println!("{sapaan} masih ada");
}
