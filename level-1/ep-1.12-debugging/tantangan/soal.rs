// Program rata-rata suhu ini hasilnya 22.88, padahal harusnya 30.75.
// Cari bug-nya dengan `dbg!`.
// Bonus: cari bug yang sama dengan breakpoint dan F10 di VS Code.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
fn main() {
    let suhu = [30.0, 32.5, 29.0, 31.5];
    let mut total = 0.0;
    for i in 0..suhu.len() - 1 {
        total += suhu[i];
    }
    let rata = total / suhu.len() as f64;
    println!("Rata-rata suhu: {rata:.2}");
}
