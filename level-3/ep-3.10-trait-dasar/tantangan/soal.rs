// Trait Harga punya harga_promo bawaan, 90 persen. Teh harganya 5000
// dan menulis harga_promo sendiri, dikurangi 1000. Yang tercetak berapa? Tebak dulu, baru jalankan.
// Bonus: hapus harga_promo dari impl Teh. Sekarang berapa?
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
trait Harga {
    fn harga(&self) -> u32;
    fn harga_promo(&self) -> u32 {
        self.harga() * 90 / 100
    }
}

struct Teh;

impl Harga for Teh {
    fn harga(&self) -> u32 {
        5000
    }
    fn harga_promo(&self) -> u32 {
        self.harga() - 1000
    }
}

fn main() {
    println!("Teh: Rp{}", Teh.harga_promo());
}
