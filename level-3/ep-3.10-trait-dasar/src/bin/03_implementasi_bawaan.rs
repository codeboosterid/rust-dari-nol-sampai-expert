// Method bawaan di trait, boleh ditimpa
struct Barista;
struct Kurir;

trait Keahlian {
    fn kerja(&self) -> String;

    fn perkenalan(&self) -> String {
        format!("Bersertifikat: {}", self.kerja())
    }
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

impl Keahlian for Kurir {
    fn kerja(&self) -> String {
        String::from("antar paket")
    }

    fn perkenalan(&self) -> String {
        format!("Kurir resmi: {}", self.kerja())
    }
}

fn main() {
    println!("Faiz. {}", Barista.perkenalan());
    println!("Huda. {}", Kurir.perkenalan());
}
