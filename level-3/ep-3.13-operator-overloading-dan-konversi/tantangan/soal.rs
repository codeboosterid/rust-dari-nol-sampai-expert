// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Harga sudah punya Add. Total mulai dari nol, lalu `total += Harga(15000)` dan `total += Harga(5000)`.
// Bonus: kalau ditolak, cari trait yang dibutuhkan, lalu tulis impl-nya.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
use std::ops::Add;

#[derive(Debug, Clone, Copy)]
struct Harga(u32);

impl Add for Harga {
    type Output = Harga;
    fn add(self, lain: Harga) -> Harga {
        Harga(self.0 + lain.0)
    }
}

fn main() {
    let mut total = Harga(0);
    total += Harga(15000);
    total += Harga(5000);
    println!("{:?}", total);
}
