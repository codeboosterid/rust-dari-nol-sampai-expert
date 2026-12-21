// SENGAJA ERROR (E0106): field &str butuh lifetime (dibahas di Level 4).
struct Penduduk {
    nama: &str,
    umur: u32,
}

fn main() {
    let alfira = Penduduk {
        nama: "Alfira",
        umur: 25,
    };
    println!("{}, {} tahun", alfira.nama, alfira.umur);
}
