// Harga dan berat sama-sama u64: tertukar tanpa ketahuan
fn ongkir(berat_gram: u64) -> u64 {
    berat_gram * 10
}

fn main() {
    let harga: u64 = 15_000;
    let berat: u64 = 2_000;
    println!("Ongkir: Rp{}", ongkir(harga));
}
