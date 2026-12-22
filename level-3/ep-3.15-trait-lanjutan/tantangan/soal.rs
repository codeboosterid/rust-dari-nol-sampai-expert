// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Barista mengisi Hasil dengan String. Di main, kita minta hasilnya sebagai u32.
// Bonus: kalau pemanggil ingin memilih sendiri tipe hasilnya, ubah Pesanan jadi trait jenis apa?
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
trait Pesanan {
    type Hasil;
    fn proses(&self) -> Self::Hasil;
}

struct Barista;

impl Pesanan for Barista {
    type Hasil = String;
    fn proses(&self) -> String {
        String::from("kopi susu")
    }
}

fn main() {
    let hasil: u32 = Barista.proses();
    println!("{}", hasil);
}
