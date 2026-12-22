// SENGAJA ERROR (E0046): impl trait tanpa method wajibnya.
struct Kurir;

trait Keahlian {
    fn kerja(&self) -> String;
}

impl Keahlian for Kurir {}

fn main() {
    let huda = Kurir;
    println!("Huda {}", huda.kerja());
}
