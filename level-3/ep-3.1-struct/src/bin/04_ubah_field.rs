// Mengubah field dengan mut
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn main() {
    let mut alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    alfira.umur += 1; // ulang tahun!
    println!("Umur sekarang: {}", alfira.umur);
    println!("{} masih di {}", alfira.nama, alfira.daerah);
}
