// Mengembalikan impl Keahlian
struct Mekanik;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Mekanik {
    fn kerja(&self) -> String {
        String::from("servis motor")
    }
}

fn petugas_hari_ini() -> impl Keahlian {
    Mekanik
}

fn main() {
    let p = petugas_hari_ini();
    println!("Petugas: {}", p.kerja());
}
