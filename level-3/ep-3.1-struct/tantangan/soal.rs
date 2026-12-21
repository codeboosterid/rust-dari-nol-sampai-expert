// Lolos atau ditolak? Tebak dulu, baru jalankan: rustc soal.rs
// Kalau ditolak, perbaiki tanpa menghapus baris apa pun.
// Bonus: tulis fn buku_baru(judul: String, penulis: String) -> Buku
// pakai field init shorthand, dengan tahun 2026.
struct Buku {
    judul: String,
    penulis: String,
    tahun: u16,
}

fn main() {
    let a = Buku {
        judul: String::from("Laskar Pelangi"),
        penulis: String::from("Andrea Hirata"),
        tahun: 2005,
    };
    let b = Buku {
        judul: String::from("Sang Pemimpi"),
        ..a
    };
    println!("{} ({})", b.judul, b.tahun);
    println!("{} oleh {}", a.judul, a.penulis);
}
