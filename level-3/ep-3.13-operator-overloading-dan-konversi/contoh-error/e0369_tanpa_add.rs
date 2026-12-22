// SENGAJA ERROR (E0369): menjumlah Harga sebelum diajari.
#[derive(Debug, Clone, Copy)]
struct Harga(u32);

fn main() {
    let soto = Harga(15000);
    let teh = Harga(5000);
    println!("{:?}", soto + teh);
}
