// Clone dulu, supaya data Alfira tetap utuh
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
    let alfira_baru = Penduduk {
        umur: 38,
        daerah: alfira.daerah.clone(),
        ..alfira
    };
    println!("{} dari {}", alfira_baru.nama, alfira_baru.daerah);
    println!("Arsip lama: {}", alfira.daerah);
}
