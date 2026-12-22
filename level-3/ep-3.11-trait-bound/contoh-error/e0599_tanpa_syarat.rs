// SENGAJA ERROR (E0599): t tanpa syarat tidak dijamin punya kerja.
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

fn umumkan<T>(orang: &T) {
    println!("Hari ini: {}", orang.kerja());
}

fn main() {
    umumkan(&Barista);
}
