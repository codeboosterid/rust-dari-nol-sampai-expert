// Satu struct boleh punya lebih dari satu blok impl
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn baru(nama: &str, umur: u32, daerah: &str) -> Self {
        Self {
            nama: String::from(nama),
            umur,
            daerah: String::from(daerah),
        }
    }
}

impl Penduduk {
    fn perkenalan(&self) -> String {
        format!("Saya {} ({}) dari {}", self.nama, self.umur, self.daerah)
    }

    fn ulang_tahun(&mut self) {
        self.umur += 1;
    }
}

fn main() {
    let mut nova = Penduduk::baru("Nova", 34, "Makassar");
    nova.ulang_tahun();
    println!("{}", nova.perkenalan());
}
