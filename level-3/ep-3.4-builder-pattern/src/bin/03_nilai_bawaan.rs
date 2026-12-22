// Yang tidak dicentang memakai nilai bawaan
#[derive(Debug)]
struct Pesanan {
    menu: String,
    pedas: u8,
    porsi: u8,
    telur: bool,
}

struct PesananBuilder {
    menu: String,
    pedas: u8,
    porsi: u8,
    telur: bool,
}

impl PesananBuilder {
    fn baru(menu: &str) -> Self {
        Self {
            menu: String::from(menu),
            pedas: 0,
            porsi: 1,
            telur: false,
        }
    }

    fn pedas(mut self, level: u8) -> Self {
        self.pedas = level;
        self
    }

    fn porsi(mut self, jumlah: u8) -> Self {
        self.porsi = jumlah;
        self
    }

    fn telur(mut self) -> Self {
        self.telur = true;
        self
    }

    fn buat(self) -> Pesanan {
        Pesanan {
            menu: self.menu,
            pedas: self.pedas,
            porsi: self.porsi,
            telur: self.telur,
        }
    }
}

fn main() {
    let biasa = PesananBuilder::baru("Mie goreng").buat();
    let pedas = PesananBuilder::baru("Mie goreng").pedas(5).buat();
    println!("{:?}", biasa);
    println!("{:?}", pedas);
}
