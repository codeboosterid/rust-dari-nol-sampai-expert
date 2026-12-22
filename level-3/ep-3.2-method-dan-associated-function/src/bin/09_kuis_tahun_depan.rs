// Kuis: method &self yang membaca umur
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn tahun_depan(&self) -> u32 {
        self.umur + 1
    }
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    println!("{} ({})", alfira.nama, alfira.daerah);
    println!("Tahun depan: {}", alfira.tahun_depan());
}
