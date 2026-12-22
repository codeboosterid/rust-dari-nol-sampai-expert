// Kuis: toples berisi f64
struct Toples<T> {
    isi: T,
}

fn main() {
    let gula = Toples { isi: 1.5 };
    println!("Gula: {} kg", gula.isi);
}
