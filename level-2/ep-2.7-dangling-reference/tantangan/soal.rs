// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Isinya angka 42 yang punya sertifikat Copy, tapi tetap ditolak. Kenapa?
// Perbaiki dengan memindahkan satu baris saja.
// Bonus: tulis fungsi `salam_untuk` yang meminjam nama dan mengembalikan kalimat halo.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn main() {
    let r;
    {
        let angka = 42;
        r = &angka;
    }
    println!("{r}");
}
