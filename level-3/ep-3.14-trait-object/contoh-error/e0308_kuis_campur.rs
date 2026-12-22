// SENGAJA ERROR (E0308): kuis: array campur tipe tanpa dyn.
struct Barista;
struct Mekanik;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

impl Keahlian for Mekanik {
    fn kerja(&self) -> String {
        String::from("servis motor")
    }
}

fn main() {
    let petugas = [&Barista, &Mekanik];
    for p in petugas {
        println!("{}", p.kerja());
    }
}
