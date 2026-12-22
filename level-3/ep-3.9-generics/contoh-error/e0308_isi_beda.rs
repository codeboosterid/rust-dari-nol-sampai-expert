// SENGAJA ERROR (E0308): toples angka diisi teks.
struct Toples<T> {
    isi: T,
}

fn main() {
    let mut nastar = Toples { isi: 40 };
    nastar.isi = "habis";
    println!("Nastar: {}", nastar.isi);
}
