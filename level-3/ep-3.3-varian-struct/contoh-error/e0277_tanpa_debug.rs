// SENGAJA ERROR (E0277): mencetak struct dengan {:?} tanpa derive.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    println!("{:?}", alfira);
}
