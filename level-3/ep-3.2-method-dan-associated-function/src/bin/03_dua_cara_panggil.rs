// alfira.perkenalan() sama dengan Penduduk::perkenalan(&alfira)
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn perkenalan(&self) -> String {
        format!("Saya {} ({}) dari {}", self.nama, self.umur, self.daerah)
    }
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    println!("{}", alfira.perkenalan());
    println!("{}", Penduduk::perkenalan(&alfira));
}
