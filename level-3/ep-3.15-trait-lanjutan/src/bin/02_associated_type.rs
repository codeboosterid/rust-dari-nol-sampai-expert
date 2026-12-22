// Tipe terkait: hasil kerja tiap keahlian
trait Pesanan {
    type Hasil;
    fn proses(&self) -> Self::Hasil;
}

struct Barista;
struct Kurir;

impl Pesanan for Barista {
    type Hasil = String;
    fn proses(&self) -> String {
        String::from("kopi susu")
    }
}

impl Pesanan for Kurir {
    type Hasil = u32;
    fn proses(&self) -> u32 {
        1024
    }
}

fn main() {
    println!("Barista: {}", Barista.proses());
    println!("Kurir: resi {}", Kurir.proses());
}
