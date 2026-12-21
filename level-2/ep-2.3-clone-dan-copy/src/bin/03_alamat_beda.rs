// Hasil clone tinggal di rak gudang yang lain
fn main() {
    let a = String::from("Melati");
    let b = a.clone();
    println!("a di gudang: {:p}", a.as_ptr());
    println!("b di gudang: {:p}", b.as_ptr());
}
