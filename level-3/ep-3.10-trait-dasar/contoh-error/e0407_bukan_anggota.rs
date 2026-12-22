// SENGAJA ERROR (E0407): method tambahan di blok impl trait.
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }

    fn istirahat(&self) {}
}

fn main() {
    let faiz = Barista;
    println!("Faiz {}", faiz.kerja());
}
