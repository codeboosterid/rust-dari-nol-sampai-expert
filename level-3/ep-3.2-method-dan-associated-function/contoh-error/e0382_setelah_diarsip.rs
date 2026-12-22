// SENGAJA ERROR (E0382): method self mengambil alih formulir.
struct Penduduk {
    nama: String,
    umur: u32,
    daerah: String,
}

impl Penduduk {
    fn arsipkan(self) -> String {
        format!("[ARSIP] {} dari {}", self.nama, self.daerah)
    }
}

fn main() {
    let alfira = Penduduk {
        nama: String::from("Alfira"),
        umur: 37,
        daerah: String::from("Malang"),
    };
    let arsip = alfira.arsipkan();
    println!("{arsip}");
    println!("{}", alfira.nama);
}
