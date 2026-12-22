// SENGAJA ERROR (E0277): struct dicetak dengan {} tanpa Display.
struct Menu {
    nama: String,
    harga: u32,
}

fn main() {
    let soto = Menu {
        nama: String::from("Soto"),
        harga: 15000,
    };
    println!("{}", soto);
}
