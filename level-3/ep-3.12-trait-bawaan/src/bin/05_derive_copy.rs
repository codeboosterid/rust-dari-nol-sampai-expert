// Copy untuk Harga(u32)
#[derive(Clone, Copy)]
struct Harga(u32);

fn main() {
    let a = Harga(15000);
    let b = a;
    println!("a = {}, b = {}", a.0, b.0);
}
