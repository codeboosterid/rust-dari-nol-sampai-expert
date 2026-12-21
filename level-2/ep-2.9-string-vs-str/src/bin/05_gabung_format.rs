// Menggabung teks dengan format!
fn main() {
    let sapaan = String::from("Halo");
    let nama = String::from("Sari");
    let kalimat = format!("{sapaan}, {nama}!"); // tidak memindah apa pun
    println!("{kalimat}");
    println!("{sapaan} masih ada");
}
