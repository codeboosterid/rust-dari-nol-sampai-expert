// Trait Keahlian dipakai Barista dan Mekanik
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
    let faiz = Barista;
    let rian = Mekanik;
    println!("Faiz {}", faiz.kerja());
    println!("Rian {}", rian.kerja());
}
