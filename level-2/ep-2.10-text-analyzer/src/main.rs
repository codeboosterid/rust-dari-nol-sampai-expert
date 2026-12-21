// Text analyzer: hitung baris, kata, dan karakter (Ep 2.10)
use std::io;

fn hitung_baris(teks: &str) -> usize {
    teks.lines().count()
}

fn hitung_kata(teks: &str) -> usize {
    teks.split_whitespace().count()
}

fn hitung_karakter(teks: &str) -> usize {
    teks.chars().count()
}

fn bersihkan(kata: &str) -> &str {
    kata.trim_matches(['.', ',', '!', '?'])
}

fn kata_terpanjang(teks: &str) -> &str {
    let mut juara = "";
    for kata in teks.split_whitespace() {
        let kata = bersihkan(kata);
        if kata.chars().count() > juara.chars().count() {
            juara = kata;
        }
    }
    juara
}

fn hitung_muncul(teks: &str, cari: &str) -> usize {
    let cari = cari.to_lowercase();
    let mut jumlah = 0;
    for kata in teks.split_whitespace() {
        if bersihkan(kata).to_lowercase() == cari {
            jumlah += 1;
        }
    }
    jumlah
}

fn main() {
    let teks = io::read_to_string(io::stdin()).expect("gagal membaca input");
    println!("=== Laporan teks ===");
    println!("Baris      : {}", hitung_baris(&teks));
    println!("Kata       : {}", hitung_kata(&teks));
    println!("Karakter   : {}", hitung_karakter(&teks));
    println!("Byte       : {}", teks.len());
    println!("Terpanjang : {}", kata_terpanjang(&teks));
    println!("'rust'     : {} kali", hitung_muncul(&teks, "rust"));
}
