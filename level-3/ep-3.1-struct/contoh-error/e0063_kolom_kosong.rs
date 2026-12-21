// SENGAJA ERROR (E0063): kolom daerah lupa diisi.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 25,
    };
    println!("{}, {} tahun, {}", alfira.nama, alfira.umur, alfira.daerah);
}
