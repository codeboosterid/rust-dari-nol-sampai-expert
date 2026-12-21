// Clone daerah, supaya formulir Alfira tetap utuh.
#[allow(dead_code)] // umur sengaja tidak dicetak di contoh ini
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
        daerah: alfira.daerah.clone(), // salinan sendiri
        ..alfira
    };
    println!("{} dari {}", faiz.nama, faiz.daerah);
    println!("{} dari {}", alfira.nama, alfira.daerah);
}
