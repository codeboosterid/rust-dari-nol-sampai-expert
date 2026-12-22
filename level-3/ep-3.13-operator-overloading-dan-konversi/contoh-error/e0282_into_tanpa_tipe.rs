// SENGAJA ERROR (E0282): into() tanpa tujuan tipe.
struct Harga(u32);

impl From<u32> for Harga {
    fn from(n: u32) -> Harga {
        Harga(n)
    }
}

fn main() {
    let n: u32 = 5000;
    let b = n.into();
    println!("Rp{}", b.0);
}
