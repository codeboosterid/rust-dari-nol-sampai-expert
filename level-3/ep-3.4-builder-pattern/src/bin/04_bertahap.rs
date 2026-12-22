// Builder diisi bertahap dengan if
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
    let lapar = true;
    let mut b = PesananBuilder::baru("Ayam taliwang").pedas(2);
    if lapar {
        b = b.porsi(2);
    }
    let p = b.buat();
    println!("{:?}", p);
}
