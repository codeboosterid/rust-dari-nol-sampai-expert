// ..alfira = field yang belum diisi, ambil dari alfira.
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
    let faiz = Penduduk {
        nama: String::from("Faiz"),
        ..alfira
    };
    println!("{}, {} tahun, {}", faiz.nama, faiz.umur, faiz.daerah);
}
