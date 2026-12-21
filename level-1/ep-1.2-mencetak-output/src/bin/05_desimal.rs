// Angka desimal dan nol di depan
fn main() {
    let pi = 3.14159;
    let antrian = 7;
    println!("Pi: {pi:.2}"); // 2 angka di belakang titik
    println!("Nomor antrian: {antrian:03}"); // isi nol di depan
    println!("Diskon: {:>8.1}%", 12.75);
}
