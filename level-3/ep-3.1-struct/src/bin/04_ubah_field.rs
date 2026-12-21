// mut berlaku untuk seluruh formulir, bukan satu field saja.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn main() {
    let mut alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 25,
        daerah: String::from("Lombok"),
    };
    alfira.umur += 1; // ulang tahun!
    println!("Umur sekarang: {}", alfira.umur);
    println!("{} masih di {}", alfira.nama, alfira.daerah);
}
