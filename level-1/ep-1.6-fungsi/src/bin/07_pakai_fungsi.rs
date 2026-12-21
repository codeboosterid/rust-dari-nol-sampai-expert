// Rumusnya dipindah ke fungsi, ditulis sekali
fn main() {
    println!("{} {} {}", total(50000), total(80000), total(30000));
}

// diskon 10% + ongkir 2000, ditulis sekali saja
fn total(harga: i32) -> i32 {
    harga - harga * 10 / 100 + 2000
}
