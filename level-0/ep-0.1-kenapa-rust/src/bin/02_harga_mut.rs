// Pakai mut supaya harga boleh diganti
fn main() {
    // `mut` artinya: nilai ini BOLEH diubah
    let mut harga = 10000;
    println!("Harga awal: {harga}");

    harga = 12000; // sekarang aman, karena sudah pakai `mut`
    println!("Harga baru: {harga}");
}
