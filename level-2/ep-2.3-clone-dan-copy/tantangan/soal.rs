// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Baris mana yang ditolak? Dan kenapa `skor` tetap bisa dicetak?
// Perbaiki supaya `tim` dan `tim2` sama-sama bisa dicetak.
// Bonus: ukur waktu clone teks 10 MB dan 100 MB di komputermu.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn main() {
    let skor = 90;
    let nama = String::from("Alfira");
    let tim = (skor, nama);
    let tim2 = tim;
    println!("{skor}");
    println!("{tim:?}");
    println!("{tim2:?}");
}
