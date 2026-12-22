// SENGAJA ERROR (E0038): trait berisi const tidak bisa jadi dyn.
trait Tarif {
    const PER_JAM: u32;
    fn biaya(&self, jam: u32) -> u32 {
        Self::PER_JAM * jam
    }
}

struct Barista;

impl Tarif for Barista {
    const PER_JAM: u32 = 25000;
}

fn main() {
    let t: &dyn Tarif = &Barista;
    println!("Rp{}", t.biaya(2));
}
