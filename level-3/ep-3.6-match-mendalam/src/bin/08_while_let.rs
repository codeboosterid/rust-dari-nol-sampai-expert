// while let memproses nota satu per satu
fn main() {
    let mut nota = vec!["Alfira", "Faiz", "Nova"];
    while let Some(nama) = nota.pop() {
        println!("Proses nota {}", nama);
    }
    println!("Nota habis");
}
