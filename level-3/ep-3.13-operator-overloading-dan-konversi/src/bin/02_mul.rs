// Impl Mul: Harga * porsi
use std::ops::Mul;

#[derive(Debug, Clone, Copy)]
struct Harga(u32);

impl Mul<u32> for Harga {
    type Output = Harga;
    fn mul(self, porsi: u32) -> Harga {
        Harga(self.0 * porsi)
    }
}

fn main() {
    let soto = Harga(15000);
    println!("{:?}", soto * 3);
}
