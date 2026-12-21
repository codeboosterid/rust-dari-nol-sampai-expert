// Mengubah jenis angka dengan as
fn main() {
    let jumlah: i32 = 3;
    let harga: f64 = 12.5;
    let total = jumlah as f64 * harga; // tuang ke f64 dulu
    println!("Total: {total}");
    let nilai = 3.99;
    println!("3.99 as i32 = {}", nilai as i32); // pecahan dibuang
    let besar: i32 = 300;
    println!("300 as u8 = {}", besar as u8); // tumpah!
}
