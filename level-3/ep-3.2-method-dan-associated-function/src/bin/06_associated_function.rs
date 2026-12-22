// Penduduk::baru, pembuat formulir dengan ::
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

    fn perkenalan(&self) -> String {
        format!("Saya {} ({}) dari {}", self.nama, self.umur, self.daerah)
    }
}

fn main() {
    let faiz = Penduduk::baru("Faiz", 25, "Lombok");
    println!("{}", faiz.perkenalan());
}
