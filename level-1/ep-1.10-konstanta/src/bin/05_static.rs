// static untuk nama toko
static NAMA_TOKO: &str = "Warung Ruslam";
const PPN_PERSEN: i64 = 11;

fn main() {
    println!("Selamat datang di {NAMA_TOKO}");
    cetak_struk(50_000);
}

fn cetak_struk(harga: i64) {
    let pajak = harga * PPN_PERSEN / 100;
    println!("{NAMA_TOKO}: {harga} + PPN {pajak}");
}
