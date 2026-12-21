// Shadowing: toples baru dengan label yang sama
fn main() {
    let level = 1;
    let level = level + 1; // toples baru, label sama
    println!("Level: {level}");

    let kata = "rust"; // isinya teks
    let kata = kata.len(); // sekarang angka: panjangnya
    println!("Panjang: {kata}");
}
