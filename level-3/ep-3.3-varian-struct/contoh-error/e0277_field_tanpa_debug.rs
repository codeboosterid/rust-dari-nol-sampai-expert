// SENGAJA ERROR (E0277): field Rupiah belum punya Debug.
struct Rupiah(u64);

#[derive(Debug)]
struct Tabungan {
    pemilik: String,
    saldo: Rupiah,
}

fn main() {
    let t = Tabungan {
        pemilik: String::from("Nova"),
        saldo: Rupiah(50_000),
    };
    println!("{:?}", t);
}
