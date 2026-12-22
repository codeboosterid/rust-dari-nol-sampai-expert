// Lolos atau ditolak? Tebak dulu, baru jalankan.
// `r` meminjam `judul`, lalu `judul` dipindah ke `simpan`, lalu `r` dipakai. Kenapa ditolak?
// Perbaiki tanpa clone, cukup ubah urutan barisnya.
// Bonus: tulis fungsi `sama_panjang` yang meminjam dua String.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn panjang(teks: &String) -> usize {
    teks.len()
}

fn main() {
    let judul = String::from("Bumi");
    let r = &judul;
    let simpan = judul;
    println!("{} huruf", panjang(r));
    println!("{simpan}");
}
