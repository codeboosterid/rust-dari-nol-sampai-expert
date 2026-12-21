// SENGAJA ERROR (E0277): struct belum bisa dicetak langsung (dibahas di Ep 3.3).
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
    println!("{:?}", alfira);
}
