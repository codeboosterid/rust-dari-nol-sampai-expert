// SENGAJA ERROR (E0594): alfira belum mut.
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
    alfira.umur = 26; // ulang tahun!
    println!("{} sekarang {} tahun", alfira.nama, alfira.umur);
}
