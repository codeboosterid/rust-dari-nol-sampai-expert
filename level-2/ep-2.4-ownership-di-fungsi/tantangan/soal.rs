// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Kenapa ditolak? Baris mana yang mengambil kunci `a`?
// Perbaiki tanpa clone: ubah `teriak` supaya mengembalikan teks asli dan hasilnya sekaligus.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn teriak(teks: String) -> String {
    teks.to_uppercase()
}

fn main() {
    let a = String::from("halo");
    let b = teriak(a);
    println!("{a} -> {b}");
}
