// Struct = cetakan formulir. Instance = formulir yang sudah terisi.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 25,
        daerah: String::from("Lombok"),
    };
    println!("{}, {} tahun, {}", alfira.nama, alfira.umur, alfira.daerah);
}
