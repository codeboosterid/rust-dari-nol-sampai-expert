// Fungsi biasa yang menerima &Penduduk
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn perkenalan(p: &Penduduk) -> String {
    format!("Saya {} ({}) dari {}", p.nama, p.umur, p.daerah)
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    println!("{}", perkenalan(&alfira));
}
