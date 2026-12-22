// SENGAJA ERROR (E0424): method lupa menulis &self.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn perkenalan() -> String {
        format!("Halo, saya {}", self.nama)
    }
}

fn main() {}
