// SENGAJA ERROR (E0277): 3 * soto: urutan terbalik belum diajari.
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
    println!("{:?}", 3 * soto);
}
