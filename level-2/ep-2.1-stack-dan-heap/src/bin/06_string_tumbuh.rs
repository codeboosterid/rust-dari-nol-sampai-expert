// String tumbuh di gudang: len dan capacity
fn main() {
    let mut pesan = String::from("halo");
    println!("{pesan} -> len {}, cap {}", pesan.len(), pesan.capacity());

    pesan.push_str(", Rust!");
    println!("{pesan} -> len {}, cap {}", pesan.len(), pesan.capacity());

    let ukuran = std::mem::size_of::<String>();
    println!("kartu String di meja: {ukuran} byte");
}
