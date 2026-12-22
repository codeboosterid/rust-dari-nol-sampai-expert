// Derive PartialEq supaya bisa ==
#[derive(PartialEq)]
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
    println!("sama? {}", soto == bakso);
    println!("harga sama? {}", soto.harga == bakso.harga);
}
