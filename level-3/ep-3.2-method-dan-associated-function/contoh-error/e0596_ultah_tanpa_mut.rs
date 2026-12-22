// SENGAJA ERROR (E0596): memanggil method &mut self pada variabel tanpa mut.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn ulang_tahun(&mut self) {
        self.umur += 1;
    }
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    alfira.ulang_tahun();
    println!("{} tahun", alfira.umur);
}
