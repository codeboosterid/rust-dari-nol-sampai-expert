// SENGAJA ERROR (E0596): mengubah buku pinjaman biasa.
fn coret(teks: &String) {
    teks.push_str("!!!");
}

fn main() {
    let buku = String::from("Laskar Pelangi");
    coret(&buku);
    println!("{buku}");
}
