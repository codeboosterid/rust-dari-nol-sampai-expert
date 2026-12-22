// Kuis: satu struct, dua trait
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

trait Ramah {
    fn sapa(&self) -> String {
        String::from("Selamat datang!")
    }
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

impl Ramah for Barista {}

fn main() {
    let faiz = Barista;
    println!("{} Faiz {}", faiz.sapa(), faiz.kerja());
}
