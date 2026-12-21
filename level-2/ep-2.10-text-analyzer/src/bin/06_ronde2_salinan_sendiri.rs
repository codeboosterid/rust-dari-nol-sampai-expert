// Ronde 2 beres: bikin salinan sendiri
fn kata_pertama(teks: &str) -> &str {
    teks.split_whitespace().next().unwrap_or("")
}

fn main() {
    let mut teks = String::from("Rust itu seru");
    let juara = kata_pertama(&teks).to_string(); // salinan sendiri
    teks.push_str(" sekali");
    println!("{juara} | {teks}");
}
