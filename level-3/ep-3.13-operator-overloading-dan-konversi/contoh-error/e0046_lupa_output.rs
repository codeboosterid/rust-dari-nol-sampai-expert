// SENGAJA ERROR (E0046): impl Add tanpa type Output.
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Harga(u32);

impl Add for Harga {
    fn add(self, lain: Harga) -> Harga {
        Harga(self.0 + lain.0)
    }
}

fn main() {
    let soto = Harga(15000);
    let teh = Harga(5000);
    println!("{:?}", soto + teh);
}
