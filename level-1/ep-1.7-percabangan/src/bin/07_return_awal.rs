// Keluar lebih awal dengan return
fn main() {
    println!("{}", harga_akhir(50000));
    println!("{}", harga_akhir(200000));
}

fn harga_akhir(harga: i32) -> i32 {
    if harga < 100000 {
        return harga; // keluar lebih awal, tanpa diskon
    }
    harga - harga * 10 / 100
}
