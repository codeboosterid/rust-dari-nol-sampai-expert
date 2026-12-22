// Nama field sama dengan nama variabel, tulis sekali
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn daftar(nama: String, umur: u32) -> Penduduk {
    Penduduk {
        nama,
        umur,
        daerah: String::from("Makassar"),
    }
}

fn main() {
    let nova = daftar(String::from("Nova"), 34);
    println!("{}, {} tahun, {}", nova.nama, nova.umur, nova.daerah);
}
