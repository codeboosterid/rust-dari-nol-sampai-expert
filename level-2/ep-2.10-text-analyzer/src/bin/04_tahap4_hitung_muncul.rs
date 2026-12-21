// Tahap 4: berapa kali sebuah kata muncul
fn hitung_muncul(teks: &str, cari: &str) -> usize {
    let cari = cari.to_lowercase();
    let mut jumlah = 0;
    for kata in teks.split_whitespace() {
        // "Rust", "rust", dan "Rust." dianggap sama
        if kata.trim_matches(['.', ',']).to_lowercase() == cari {
            jumlah += 1;
        }
    }
    jumlah
}

fn main() {
    let teks = "Rust itu seru. Belajar rust tiap hari, pakai Rust.";
    println!("{} kali", hitung_muncul(teks, "rust"));
}
