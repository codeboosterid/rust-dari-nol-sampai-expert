// Pembuat dengan empat argumen: pedas dan porsi tertukar
#[derive(Debug)]
struct Pesanan {
    menu: String,
    pedas: u8,
    porsi: u8,
    telur: bool,
}

impl Pesanan {
    fn baru(menu: &str, pedas: u8, porsi: u8, telur: bool) -> Self {
        Self {
            menu: String::from(menu),
            pedas,
            porsi,
            telur,
        }
    }
}

fn main() {
    // maunya: pedas level 3, porsi 2
    let p = Pesanan::baru("Nasi goreng", 2, 3, true);
    println!("{:?}", p);
}
