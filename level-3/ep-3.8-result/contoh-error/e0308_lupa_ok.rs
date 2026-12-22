// SENGAJA ERROR (E0308): mengembalikan angka tanpa Ok(...).
fn kembalian(total: u32, bayar: u32) -> Result<u32, String> {
    if bayar < total {
        Err(String::from("uang kurang"))
    } else {
        bayar - total
    }
}

fn main() {
    println!("{:?}", kembalian(20000, 25000));
}
