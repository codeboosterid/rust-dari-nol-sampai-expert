// Rupiah sama besarnya dengan u64
struct Rupiah(u64);

fn main() {
    println!("u64: {} byte", std::mem::size_of::<u64>());
    println!("Rupiah: {} byte", std::mem::size_of::<Rupiah>());
}
