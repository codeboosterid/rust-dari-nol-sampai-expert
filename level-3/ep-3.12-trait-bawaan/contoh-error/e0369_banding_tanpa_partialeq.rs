// SENGAJA ERROR (E0369): membandingkan Menu dengan ==.
struct Menu {
    nama: String,
    harga: u32,
}

fn main() {
    let soto = Menu {
        nama: String::from("Soto"),
        harga: 15000,
    };
    let bakso = Menu {
        nama: String::from("Bakso"),
        harga: 15000,
    };
    println!("{}", soto == bakso);
}
