// Hook: dua teks diubah jadi angka
fn main() {
    let a: Result<u32, _> = "20000".parse();
    let b: Result<u32, _> = "20rb".parse();
    println!("{:?}", a);
    println!("{:?}", b);
}
