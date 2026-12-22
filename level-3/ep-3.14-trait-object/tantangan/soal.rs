// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Barista sekarang punya derive Debug. Kita minta `Box<dyn Keahlian + Debug>`, lalu cetak dengan `{:?}`.
// Bonus: kalau ditolak, baca bagian help, dan cari cara agar Debug tetap ikut.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
use std::fmt::Debug;

#[derive(Debug)]
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

fn main() {
    let p: Box<dyn Keahlian + Debug> = Box::new(Barista);
    println!("{:?}: {}", p, p.kerja());
}
