// &mut self: method yang mengubah isi formulir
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
    let mut alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    alfira.ulang_tahun();
    alfira.ulang_tahun();
    println!("{} ({}): {}", alfira.nama, alfira.daerah, alfira.umur);
}
