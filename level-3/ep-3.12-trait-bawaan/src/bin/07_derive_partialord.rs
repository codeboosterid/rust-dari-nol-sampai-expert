// Derive PartialOrd supaya bisa <
#[derive(Debug, PartialEq, PartialOrd)]
struct Harga(u32);

fn main() {
    let soto = Harga(15000);
    let rendang = Harga(25000);
    println!("{}", soto < rendang);
    println!("{:?}", soto.partial_cmp(&rendang));
}
