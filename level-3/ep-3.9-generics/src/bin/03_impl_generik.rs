// Blok impl<T> dengan baru dan ambil
struct Toples<T> {
    isi: T,
}

impl<T> Toples<T> {
    fn baru(isi: T) -> Self {
        Toples { isi }
    }

    fn ambil(self) -> T {
        self.isi
    }
}

fn main() {
    let nastar = Toples::baru(40);
    let catatan = Toples::baru(String::from("pesanan Nova"));
    println!("Diambil: {} biji", nastar.ambil());
    println!("Diambil: {}", catatan.ambil());
}
