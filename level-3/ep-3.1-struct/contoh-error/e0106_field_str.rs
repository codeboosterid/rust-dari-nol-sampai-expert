// SENGAJA ERROR (E0106): field &str butuh lifetime.
struct Penduduk {
    nama: &str,
    umur: u32,
}

fn main() {
    let alfira = Penduduk {
        nama: "Alfira",
        umur: 37,
    };
    println!("{} {}", alfira.nama, alfira.umur);
}
