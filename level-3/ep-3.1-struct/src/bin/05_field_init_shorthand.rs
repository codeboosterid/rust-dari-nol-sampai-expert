// Nama field = nama variabel? Cukup tulis sekali.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

fn daftar(nama: String, umur: u32) -> Penduduk {
    Penduduk {
        nama, // singkatan dari nama: nama
        umur, // singkatan dari umur: umur
        daerah: String::from("Lombok"),
    }
}

fn main() {
    let nova = daftar(String::from("Nova"), 19);
    println!("{}, {} tahun, {}", nova.nama, nova.umur, nova.daerah);
}
