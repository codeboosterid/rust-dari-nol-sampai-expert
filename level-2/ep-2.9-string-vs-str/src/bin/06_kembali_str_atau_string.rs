// Kapan mengembalikan &str, kapan String
fn inisial(nama: &str) -> &str {
    &nama[..1] // bagian dari input: &str
}

fn sapaan(nama: &str) -> String {
    format!("Halo, {nama}!") // teks baru: String
}

fn main() {
    println!("{} | {}", inisial("Alfira"), sapaan("Alfira"));
}
