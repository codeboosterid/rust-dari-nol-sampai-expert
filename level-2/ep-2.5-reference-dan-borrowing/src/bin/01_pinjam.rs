// Fungsi cukup meminjam, kunci tidak pindah
fn hitung_huruf(teks: &String) -> usize {
    teks.len()
} // teks cuma pinjaman: tidak ada yang di-drop

fn main() {
    let kalimat = String::from("Rust itu seru");
    let n = hitung_huruf(&kalimat); // pinjamkan, jangan berikan
    println!("{kalimat} punya {n} byte");
}
