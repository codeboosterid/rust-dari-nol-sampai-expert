// Mengukur waktu move dan clone untuk teks 100 MB
use std::time::Instant;

fn main() {
    let besar = "a".repeat(100_000_000); // 100 MB teks

    let mulai = Instant::now();
    let pindah = besar; // move: cuma kartu 24 byte
    println!("move : {:?}", mulai.elapsed());

    let mulai = Instant::now();
    let kembar = pindah.clone(); // clone: salin 100 MB
    println!("clone: {:?}", mulai.elapsed());

    println!("{} {}", pindah.len(), kembar.len());
}
