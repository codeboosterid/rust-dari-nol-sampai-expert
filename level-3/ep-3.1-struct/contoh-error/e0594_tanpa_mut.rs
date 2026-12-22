// SENGAJA ERROR (E0594): mengubah field tanpa mut.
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
    alfira.umur = 38; // ulang tahun!
    println!("{} sekarang {} tahun", alfira.nama, alfira.umur);
}
