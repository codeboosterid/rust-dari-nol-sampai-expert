// * membuka catatan pinjaman dan mengambil isinya
fn main() {
    let umur = 17;
    let r = &umur; // r menunjuk ke umur
    println!("r = {r}"); // println otomatis membaca isinya
    let tahun_depan = *r + 1; // * = buka catatan, ambil isinya
    println!("tahun depan: {tahun_depan}");
}
