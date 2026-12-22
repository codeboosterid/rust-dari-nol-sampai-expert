// Struct tanpa isian, ukurannya 0 byte
#[derive(Debug)]
struct Lunas;

fn main() {
    let tanda = Lunas;
    println!("{:?}", tanda);
    println!("{} byte", std::mem::size_of::<Lunas>());
}
