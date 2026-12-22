// Konstanta di trait: tarif per jam
trait Tarif {
    const PER_JAM: u32;
    fn biaya(&self, jam: u32) -> u32 {
        Self::PER_JAM * jam
    }
}

struct Barista;
struct Mekanik;

impl Tarif for Barista {
    const PER_JAM: u32 = 25000;
}

impl Tarif for Mekanik {
    const PER_JAM: u32 = 40000;
}

fn main() {
    println!("Barista per jam: Rp{}", Barista::PER_JAM);
    println!("Mekanik 2 jam: Rp{}", Mekanik.biaya(2));
}
