// SENGAJA ERROR (E0502): teks diubah saat stabilonya masih dipakai.
fn kata_pertama(s: &String) -> &str {
    for (i, huruf) in s.char_indices() {
        if huruf == ' ' {
            return &s[..i];
        }
    }
    &s[..]
}

fn main() {
    let mut kalimat = String::from("Rust itu seru");
    let kata = kata_pertama(&kalimat);
    kalimat.clear();
    println!("{kata}");
}
