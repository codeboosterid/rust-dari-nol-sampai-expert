// Impl From, lalu into() ikut gratis
struct Harga(u32);

impl From<u32> for Harga {
    fn from(n: u32) -> Harga {
        Harga(n)
    }
}

fn main() {
    let a = Harga::from(15000);
    let n: u32 = 5000;
    let b: Harga = n.into();
    println!("Rp{} dan Rp{}", a.0, b.0);
}
