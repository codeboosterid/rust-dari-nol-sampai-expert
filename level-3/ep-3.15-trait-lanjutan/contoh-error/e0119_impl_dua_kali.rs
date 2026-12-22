// SENGAJA ERROR (E0119): dua impl associated type untuk tipe yang sama.
trait Pesanan {
    type Hasil;
    fn proses(&self) -> Self::Hasil;
}

struct Barista;

impl Pesanan for Barista {
    type Hasil = String;
    fn proses(&self) -> String {
        String::from("kopi susu")
    }
}

impl Pesanan for Barista {
    type Hasil = u32;
    fn proses(&self) -> u32 {
        2
    }
}

fn main() {}
