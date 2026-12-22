// SENGAJA ERROR (E0053): bentuk method beda dengan di trait.
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> &str {
        "menyeduh kopi"
    }
}

fn main() {
    let faiz = Barista;
    println!("Faiz {}", faiz.kerja());
}
