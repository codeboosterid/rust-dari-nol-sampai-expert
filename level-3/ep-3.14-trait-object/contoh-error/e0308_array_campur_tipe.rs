// SENGAJA ERROR (E0308): array berisi Barista, Mekanik, dan Kurir langsung.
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

fn main() {
    let petugas = [Barista, Mekanik, Kurir];
    for p in petugas {
        println!("Piket: {}", p.kerja());
    }
}
