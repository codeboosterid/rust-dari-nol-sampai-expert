// Fungsi pembuat formulir, ditulis lengkap
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn daftar(nama: String, umur: u32) -> Penduduk {
    Penduduk {
        nama: nama,
        umur: umur,
        daerah: String::from("Makassar"),
    }
}

fn main() {
    let nova = daftar(String::from("Nova"), 34);
    println!("{}, {} tahun, {}", nova.nama, nova.umur, nova.daerah);
}
