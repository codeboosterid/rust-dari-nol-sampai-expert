// SENGAJA ERROR (E0384): mengganti isi variabel tanpa mut.
fn main() {
    // `let` = bikin variabel, kotak penyimpan nilai
    let harga = 10000;

    // Coba ganti harganya...
    harga = 12000;

    println!("Harga: {harga}");
}
