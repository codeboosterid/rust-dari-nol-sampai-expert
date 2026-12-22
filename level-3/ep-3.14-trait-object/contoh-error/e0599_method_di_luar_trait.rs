// SENGAJA ERROR (E0599): memanggil method milik Barista lewat &dyn Keahlian.
struct Barista;

impl Barista {
    fn racik(&self) -> String {
        String::from("racik kopi susu")
    }
}

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

fn main() {
    let p: &dyn Keahlian = &Barista;
    println!("{}", p.racik());
}
