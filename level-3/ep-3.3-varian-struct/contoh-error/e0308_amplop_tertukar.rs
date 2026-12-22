// SENGAJA ERROR (E0308): amplop Rupiah dikirim ke parameter Gram.
struct Rupiah(u64);
struct Gram(u64);

fn ongkir(berat: Gram) -> Rupiah {
    Rupiah(berat.0 * 10)
}

fn main() {
    let harga = Rupiah(15_000);
    let berat = Gram(2_000);
    let biaya = ongkir(harga);
}
