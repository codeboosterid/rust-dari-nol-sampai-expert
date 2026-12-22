// SENGAJA ERROR (E0277): syarat Debug belum dipenuhi Mekanik.
struct Mekanik;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Mekanik {
    fn kerja(&self) -> String {
        String::from("servis motor")
    }
}

use std::fmt::Debug;

fn umumkan<T: Keahlian + Debug>(orang: &T) {
    println!("{:?}: {}", orang, orang.kerja());
}

fn main() {
    umumkan(&Mekanik);
}
