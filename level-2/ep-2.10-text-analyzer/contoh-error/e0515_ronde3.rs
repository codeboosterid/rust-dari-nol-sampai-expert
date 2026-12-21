// SENGAJA ERROR (E0515): ronde 3: mengembalikan pinjaman ke variabel lokal.
fn kecilkan(kata: &str) -> &str {
    let kecil = kata.to_lowercase(); // String baru di dalam fungsi
    &kecil
}

fn main() {
    println!("{}", kecilkan("RUST"));
}
