// Dua syarat sekaligus: Keahlian + Debug
#[derive(Debug)]
struct Barista;
#[derive(Debug)]
struct Kurir;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

impl Keahlian for Kurir {
    fn kerja(&self) -> String {
        String::from("antar paket")
    }
}

use std::fmt::Debug;

fn umumkan<T: Keahlian + Debug>(orang: &T) {
    println!("{:?}: {}", orang, orang.kerja());
}

fn main() {
    umumkan(&Barista);
    umumkan(&Kurir);
}
