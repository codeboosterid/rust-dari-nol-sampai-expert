// SENGAJA ERROR (E0746): mengembalikan dyn Keahlian tanpa Box.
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

fn petugas(hari: &str) -> dyn Keahlian {
    if hari == "Minggu" { Barista } else { Mekanik }
}

fn main() {
    println!("{}", petugas("Senin").kerja());
}
