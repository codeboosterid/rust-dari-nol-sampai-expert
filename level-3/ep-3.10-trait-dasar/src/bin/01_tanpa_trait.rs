// Barista dan Kurir punya method masing-masing, namanya beda-beda
struct Barista;
struct Kurir;

impl Barista {
    fn kerja(&self) -> String {
        String::from("menyeduh kopi")
    }
}

impl Kurir {
    fn kirim(&self) -> String {
        String::from("antar paket")
    }
}

fn main() {
    println!("Faiz {}", Barista.kerja());
    println!("Huda {}", Kurir.kirim());
}
