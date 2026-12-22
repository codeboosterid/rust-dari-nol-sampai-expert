// SENGAJA ERROR (E0382): builder dipakai lagi setelah buat().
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
    let b = PesananBuilder::baru("Sate").pedas(1);
    let p1 = b.buat();
    let p2 = b.porsi(2).buat();
    println!("{:?} {:?}", p1, p2);
}
