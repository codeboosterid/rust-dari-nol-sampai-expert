// SENGAJA ERROR (E0382): ronde 1: fungsi mengambil kunci teks.
fn hitung_kata(teks: String) -> usize {
    teks.split_whitespace().count()
}

fn main() {
    let teks = String::from("Rust itu seru");
    let n = hitung_kata(teks);
    println!("{n} kata dalam: {teks}");
}
