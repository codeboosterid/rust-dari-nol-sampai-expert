// SENGAJA ERROR (E0046): impl Tarif tanpa mengisi PER_JAM.
trait Tarif {
    const PER_JAM: u32;
    fn biaya(&self, jam: u32) -> u32 {
        Self::PER_JAM * jam
    }
}

struct Barista;

impl Tarif for Barista {}

fn main() {
    println!("Rp{}", Barista.biaya(2));
}
