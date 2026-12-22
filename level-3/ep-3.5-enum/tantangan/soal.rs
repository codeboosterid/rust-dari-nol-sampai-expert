// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Lampu lalu lintas di Malang: merah 60 detik, hijau 45. Lihat method durasi baik-baik.
// Kalau ditolak, perbaiki supaya kuning 5 detik.
// Bonus: tambah method berikutnya: merah ke hijau, hijau ke kuning, kuning ke merah.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
enum Lampu {
    Merah,
    Kuning,
    Hijau,
}

impl Lampu {
    fn durasi(&self) -> u32 {
        match self {
            Lampu::Merah => 60,
            Lampu::Hijau => 45,
        }
    }
}

fn main() {
    let lampu = Lampu::Kuning;
    println!("Kuning: {} detik", lampu.durasi());
}
