// Method &self yang menjawab ya atau tidak
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn wajib_ktp(&self) -> bool {
        self.umur >= 17
    }
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    let dinda = Penduduk {
        nama: String::from("Dinda"),
        umur: 15,
        daerah: String::from("Kediri"),
    };
    let a = alfira.wajib_ktp();
    let d = dinda.wajib_ktp();
    println!("{} ({}): {a}", alfira.nama, alfira.daerah);
    println!("{} ({}): {d}", dinda.nama, dinda.daerah);
}
