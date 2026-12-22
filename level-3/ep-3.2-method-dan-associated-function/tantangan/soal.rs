// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Struct Tabungan punya pembuat baru, method setor, dan method info. Nova menyetor 50000.
// Kalau ditolak, perbaiki dengan menambah satu kata saja.
// Bonus: tambah method tarik yang menolak kalau saldonya kurang.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
struct Tabungan {
    pemilik: String,
    saldo: u64,
}

impl Tabungan {
    fn baru(pemilik: &str) -> Self {
        Self {
            pemilik: String::from(pemilik),
            saldo: 0,
        }
    }

    fn setor(&mut self, jumlah: u64) {
        self.saldo += jumlah;
    }

    fn info(&self) -> String {
        format!("{}: Rp{}", self.pemilik, self.saldo)
    }
}

fn main() {
    let t = Tabungan::baru("Nova");
    t.setor(50_000);
    println!("{}", t.info());
}
