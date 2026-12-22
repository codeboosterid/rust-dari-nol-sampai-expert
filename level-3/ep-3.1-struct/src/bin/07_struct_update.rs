// Menyalin sisa kolom dengan ..alfira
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
    let alfira_baru = Penduduk { umur: 38, ..alfira };
    println!("{}, {} tahun", alfira_baru.nama, alfira_baru.umur);
}
