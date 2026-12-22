// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Suhu Kota Batu 20 derajat Celsius diubah ke Fahrenheit, lalu dicetak.
// Kalau ditolak, perbaiki dengan menambah satu baris.
// Bonus: tulis fungsi kebalikannya, ke_celsius.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
struct Celsius(f64);
struct Fahrenheit(f64);

fn ke_fahrenheit(c: Celsius) -> Fahrenheit {
    Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
}

fn main() {
    let suhu_batu = Celsius(20.0);
    let f = ke_fahrenheit(suhu_batu);
    println!("{:?}", f);
}
