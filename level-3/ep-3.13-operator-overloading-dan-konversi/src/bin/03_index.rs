// Impl Index: nota[0]
use std::ops::Index;

struct Harga(u32);

struct Nota {
    isi: [Harga; 2],
}

impl Index<usize> for Nota {
    type Output = Harga;
    fn index(&self, i: usize) -> &Harga {
        &self.isi[i]
    }
}

fn main() {
    let nota = Nota {
        isi: [Harga(15000), Harga(5000)],
    };
    println!("Rp{}", nota[1].0);
}
