// SENGAJA ERROR (E0308): arm menghasilkan jenis yang berbeda.
fn main() {
    let hari = 6;
    let nama = match hari {
        1 => "Senin",
        2 => 2,
        _ => "???",
    };
    println!("{nama}");
}
