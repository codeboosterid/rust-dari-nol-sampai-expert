// SENGAJA ERROR (E0277): impl Pelatih untuk Kurir yang belum punya Keahlian.
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

trait Mentor: Keahlian {
    fn ajari(&self) -> String {
        format!("ayo belajar {}", self.kerja())
    }
}

struct Kurir;

impl Mentor for Kurir {}

fn main() {
    println!("{}", Barista.kerja());
}
