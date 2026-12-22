// SENGAJA ERROR (E0599): associated function dipanggil dengan titik.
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

fn main() {
    let faiz = Penduduk::baru("Faiz", 25, "Lombok");
    let rian = faiz.baru("Rian", 40, "Kendari");
}
