// Cetakan Penduduk dan satu formulir terisi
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
    println!("{}, {} tahun, {}", alfira.nama, alfira.umur, alfira.daerah);
}
