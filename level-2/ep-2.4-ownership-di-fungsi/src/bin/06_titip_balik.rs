// Kunci dititipkan lalu dikembalikan
fn tambah_tanya(mut teks: String) -> String {
    teks.push_str(", apa kabar?");
    teks // kunci dikembalikan
}

fn main() {
    let pesan = String::from("Halo");
    let pesan = tambah_tanya(pesan);
    println!("{pesan}");
}
