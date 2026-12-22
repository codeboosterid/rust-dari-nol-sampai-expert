// Enum generik Kotak<T>
enum Kotak<T> {
    Isi(T),
    Kosong,
}

fn main() {
    let menu: Kotak<&str> = Kotak::Isi("Soto");
    let harga: Kotak<u32> = Kotak::Kosong;
    if let Kotak::Isi(m) = menu {
        println!("Menu: {}", m);
    }
    if let Kotak::Kosong = harga {
        println!("Harga belum diisi");
    }
}
