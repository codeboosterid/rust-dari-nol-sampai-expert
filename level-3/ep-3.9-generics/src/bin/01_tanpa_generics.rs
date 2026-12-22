// Dua struct toples yang isinya hampir sama
struct ToplesAngka {
    isi: u32,
}

struct ToplesTeks {
    isi: String,
}

fn main() {
    let nastar = ToplesAngka { isi: 40 };
    let catatan = ToplesTeks {
        isi: String::from("pesanan Nova"),
    };
    println!("Nastar: {}", nastar.isi);
    println!("Catatan: {}", catatan.isi);
}
