// SENGAJA ERROR (E0425): menulis impl Toples<T> tanpa impl<T>.
struct Toples<T> {
    isi: T,
}

impl Toples<T> {
    fn ambil(self) -> T {
        self.isi
    }
}

fn main() {
    let nastar = Toples { isi: 40 };
    println!("{}", nastar.ambil());
}
