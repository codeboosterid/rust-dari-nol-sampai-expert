// Rak di gudang dikembalikan saat pemiliknya selesai
fn main() {
    let umur = 25;
    {
        let pesan = String::from("halo");
        println!("{pesan}, umur {umur}");
    } // pesan selesai: raknya dikembalikan
    println!("umur masih {umur}");
}
