// Array Box<dyn Keahlian>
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
    let petugas: [Box<dyn Keahlian>; 3] = [Box::new(Barista), Box::new(Mekanik), Box::new(Kurir)];
    for p in petugas {
        println!("Piket: {}", p.kerja());
    }
}
