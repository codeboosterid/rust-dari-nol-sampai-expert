// type Rupiah = i64
type Rupiah = i64; // nama panggilan untuk i64

fn total(harga: Rupiah, ongkir: Rupiah) -> Rupiah {
    harga + ongkir
}

fn main() {
    let bayar: Rupiah = total(50_000, 2_000);
    let biasa: i64 = bayar; // tetap i64, boleh
    println!("{bayar} {biasa}");
}
