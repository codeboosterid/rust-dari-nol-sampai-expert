// const dengan nama yang jelas
const PPN_PERSEN: i64 = 11;
const ONGKIR: i64 = 2_000;

fn main() {
    let harga = 50_000;
    let pajak = harga * PPN_PERSEN / 100;
    let total = harga + pajak + ONGKIR;
    println!("Pajak: {pajak}, total: {total}");
}
