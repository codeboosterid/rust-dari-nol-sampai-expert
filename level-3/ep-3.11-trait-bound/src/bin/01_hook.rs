// Hook: satu fungsi untuk Barista, Mekanik, dan Kurir
struct Barista;
struct Mekanik;
struct Kurir;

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

impl Keahlian for Kurir {
    fn kerja(&self) -> String {
        String::from("antar paket")
    }
}

fn umumkan(orang: &impl Keahlian) {
    println!("Hari ini: {}", orang.kerja());
}

fn main() {
    umumkan(&Barista);
    umumkan(&Mekanik);
    umumkan(&Kurir);
}
