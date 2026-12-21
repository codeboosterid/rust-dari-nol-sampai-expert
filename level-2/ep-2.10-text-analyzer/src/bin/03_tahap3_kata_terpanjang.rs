// Tahap 3: kata terpanjang tanpa tanda baca
fn bersihkan(kata: &str) -> &str {
    kata.trim_matches(['.', ',', '!', '?']) // buang tanda baca di ujung
}

fn kata_terpanjang(teks: &str) -> &str {
    let mut juara = "";
    for kata in teks.split_whitespace() {
        let kata = bersihkan(kata);
        if kata.chars().count() > juara.chars().count() {
            juara = kata; // pindahkan stabilo ke kata ini
        }
    }
    juara
}

fn main() {
    println!("{}", kata_terpanjang("Belajar Rust di kafé, menyenangkan!"));
}
