// SENGAJA ERROR (E0599): memanggil method trait yang belum diimpl.
struct Kurir;

trait Keahlian {
    fn kerja(&self) -> String;
}

fn main() {
    let huda = Kurir;
    println!("Huda {}", huda.kerja());
}
