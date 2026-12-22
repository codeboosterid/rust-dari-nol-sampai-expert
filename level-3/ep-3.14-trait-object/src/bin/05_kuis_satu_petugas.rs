// Kuis: satu petugas di Box<dyn>
struct Kurir;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Kurir {
    fn kerja(&self) -> String {
        String::from("antar paket")
    }
}

fn main() {
    let p: &dyn Keahlian = &Kurir;
    println!("{}", p.kerja());
}
