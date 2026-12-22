// is_ok, is_err, dan unwrap_or
fn main() {
    let a: Result<u32, _> = "20000".parse();
    let b: Result<u32, _> = "20rb".parse();
    println!("a berhasil? {}", a.is_ok());
    println!("b gagal? {}", b.is_err());
    println!("b atau 0: {}", b.unwrap_or(0));
}
