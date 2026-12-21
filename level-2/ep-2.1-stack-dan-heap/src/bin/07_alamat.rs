// Alamat di meja dan alamat di gudang
fn main() {
    let umur: i32 = 25;
    let kota = String::from("Bandung");

    println!("umur di meja         : {:p}", &umur);
    println!("kartu kota di meja   : {:p}", &kota);
    println!("isi kota di gudang   : {:p}", kota.as_ptr());
}
