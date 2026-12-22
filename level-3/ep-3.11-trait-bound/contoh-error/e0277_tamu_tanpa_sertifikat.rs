// SENGAJA ERROR (E0277): tamu tidak punya sertifikat Keahlian.
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

struct Tamu;

fn umumkan<T: Keahlian>(orang: &T) {
    println!("Hari ini: {}", orang.kerja());
}

fn main() {
    umumkan(&Tamu);
}
