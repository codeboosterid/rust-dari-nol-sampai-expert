// dbg! untuk struct
#[derive(Debug)]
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
    dbg!(&alfira.umur);
    dbg!(&alfira);
}
