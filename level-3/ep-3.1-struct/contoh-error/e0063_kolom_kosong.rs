// SENGAJA ERROR (E0063): ada kolom yang lupa diisi.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
    };
    println!("{}", alfira.nama);
}
