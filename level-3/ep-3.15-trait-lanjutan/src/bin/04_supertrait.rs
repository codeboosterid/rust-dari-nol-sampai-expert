// Supertrait: Pelatih butuh Keahlian
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

trait Mentor: Keahlian {
    fn ajari(&self) -> String {
        format!("ayo belajar {}", self.kerja())
    }
}

impl Mentor for Barista {}

fn main() {
    println!("Barista: {}", Barista.ajari());
}
