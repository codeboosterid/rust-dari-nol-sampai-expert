// Berapa byte satu formulir Penduduk
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn main() {
    println!("{} byte", std::mem::size_of::<Penduduk>());
}
