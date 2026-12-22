// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Gabungkan dua bentuk tadi: `&impl Keahlian + Debug` langsung di parameter.
// Kalau ditolak, ikuti saran help.
// Bonus: tulis ulang fungsi itu dengan T dan where.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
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

use std::fmt::Debug;

fn umumkan(orang: &impl Keahlian + Debug) {
    println!("{:?}: {}", orang, orang.kerja());
}

fn main() {
    umumkan(&Barista);
}
