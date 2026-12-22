// Memberi tahu tipe dengan turbofish ::<u32>
fn main() {
    let a: u32 = "20000".parse().unwrap();
    let b = "20000".parse::<u32>().unwrap();
    println!("a = {}, b = {}", a, b);
}
