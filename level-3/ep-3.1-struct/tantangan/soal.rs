// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Buku b dibuat dari buku a pakai `..a`, lalu a dicetak lagi.
// Kalau ditolak, perbaiki tanpa menghapus baris apa pun.
// Bonus: tulis fn buku_baru(judul: String, penulis: String) -> Buku pakai field init shorthand.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
struct Buku {
    judul: String,
    penulis: String,
    tahun: u16,
}

fn main() {
    let a = Buku {
        judul: String::from("Kisah Lombok I"),
        penulis: String::from("Sari Wulandari"),
        tahun: 2025,
    };
    let b = Buku {
        judul: String::from("Kisah Malang"),
        ..a
    };
    println!("{} ({})", b.judul, b.tahun);
    println!("{} oleh {}", a.judul, a.penulis);
}
