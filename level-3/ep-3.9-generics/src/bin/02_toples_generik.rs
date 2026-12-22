// Satu Toples<T> untuk angka maupun teks
struct Toples<T> {
    isi: T,
}

fn main() {
    let nastar = Toples { isi: 40 };
    let gula = Toples { isi: 1.5 };
    let catatan = Toples {
        isi: String::from("pesanan Nova"),
    };
    println!("Nastar: {} biji", nastar.isi);
    println!("Gula: {} kg", gula.isi);
    println!("Catatan: {}", catatan.isi);
}
