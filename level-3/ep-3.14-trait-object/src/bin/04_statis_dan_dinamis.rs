// Static dispatch dan dynamic dispatch, plus ukuran pointernya
struct Barista;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

fn statis(orang: &impl Keahlian) {
    println!("statis: {}", orang.kerja());
}

fn dinamis(orang: &dyn Keahlian) {
    println!("dinamis: {}", orang.kerja());
}

fn main() {
    statis(&Barista);
    dinamis(&Barista);
    println!("&Barista: {} byte", size_of::<&Barista>());
    println!("&dyn Keahlian: {} byte", size_of::<&dyn Keahlian>());
}
