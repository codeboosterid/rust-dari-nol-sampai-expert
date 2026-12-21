// Skor diganti dan ditambah bonus, berkat mut
fn main() {
    let mut skor = 10; // toples tutup ulir: boleh diganti
    println!("Skor awal: {skor}");
    skor = 20;
    println!("Skor baru: {skor}");
    skor = skor + 5; // ambil isi lama, tambah 5
    println!("Bonus: {skor}");
}
