// SENGAJA ERROR (E0382): daerah sudah pindah ke faiz.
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
    println!("{} dari {}", faiz.nama, faiz.daerah);
    println!("{} dari {}", alfira.nama, alfira.daerah);
}
