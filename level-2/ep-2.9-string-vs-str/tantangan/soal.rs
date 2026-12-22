// Lolos atau ditolak? Tebak dulu, baru jalankan.
// `hitung_vokal` dipanggil dengan teks dalam kutip. Kenapa ditolak,
// dan satu kata apa yang perlu diganti?
// Bonus: tulis fungsi `tanpa_spasi` yang membuang semua spasi dari teks.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
fn hitung_vokal(teks: &String) -> usize {
    let mut n = 0;
    for h in teks.chars() {
        if "aiueoAIUEO".contains(h) {
            n += 1;
        }
    }
    n
}

fn main() {
    println!("{}", hitung_vokal("Rust itu seru"));
}
