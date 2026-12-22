// Syarat dipindah ke where supaya rapi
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

fn sif<A, B>(pagi: &A, malam: &B)
where
    A: Keahlian + Debug,
    B: Keahlian + Debug,
{
    println!("Pagi {:?}: {}", pagi, pagi.kerja());
    println!("Malam {:?}: {}", malam, malam.kerja());
}

fn main() {
    sif(&Barista, &Kurir);
}
