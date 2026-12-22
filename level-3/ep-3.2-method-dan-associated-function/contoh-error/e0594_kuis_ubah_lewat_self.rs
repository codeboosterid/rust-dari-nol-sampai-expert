// SENGAJA ERROR (E0594): kuis: mengubah field lewat &self.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn pindah_ke(&self, b: &str) {
        self.daerah = String::from(b);
    }
}

fn main() {}
