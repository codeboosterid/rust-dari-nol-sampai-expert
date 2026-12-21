// SENGAJA ERROR (E0502): ronde 2: teks diubah saat stabilo masih dipakai.
fn kata_pertama(teks: &str) -> &str {
    teks.split_whitespace().next().unwrap_or("")
}

fn main() {
    let mut teks = String::from("Rust itu seru");
    let juara = kata_pertama(&teks); // stabilo di teks
    teks.push_str(" sekali"); // teks mau diubah
    println!("{juara}");
}
