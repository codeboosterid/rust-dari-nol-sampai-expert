// Fungsi yang mengembalikan slice
fn kata_pertama(s: &String) -> &str {
    for (i, huruf) in s.char_indices() {
        if huruf == ' ' {
            return &s[..i]; // potong sampai spasi
        }
    }
    &s[..] // tidak ada spasi: semuanya
}

fn main() {
    let kalimat = String::from("Rust itu seru");
    println!("{}", kata_pertama(&kalimat));
}
