// Blok {} juga menghasilkan nilai
fn main() {
    let total = {
        let harga = 20000;
        let ongkir = 5000;
        harga + ongkir // nilai blok
    };
    println!("Total: {total}");
}
