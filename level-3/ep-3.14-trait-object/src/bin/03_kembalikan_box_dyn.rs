// Mengembalikan tipe berbeda lewat Box<dyn Keahlian>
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

fn petugas(hari: &str) -> Box<dyn Keahlian> {
    if hari == "Minggu" {
        Box::new(Barista)
    } else {
        Box::new(Mekanik)
    }
}

fn main() {
    println!("Minggu: {}", petugas("Minggu").kerja());
    println!("Senin: {}", petugas("Senin").kerja());
}
