// Lolos atau ditolak? Tebak dulu, baru jalankan.
// Fungsi nama_bank memakai let else. Kalau bukan transfer, ia mencetak "bukan transfer".
// Kalau ditolak, ubah satu baris supaya Faiz tercetak Bank BRI dan Alfira tercetak bukan transfer.
// Bonus: tulis ulang fungsi itu memakai match.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs
enum Bayar {
    Tunai,
    Transfer(String),
    Qris { kode: String, nominal: u32 },
}

fn nama_bank(cara: &Bayar) -> String {
    let Bayar::Transfer(bank) = cara else {
        println!("bukan transfer");
    };
    format!("Bank {}", bank)
}

fn main() {
    let faiz = Bayar::Transfer(String::from("BRI"));
    let alfira = Bayar::Tunai;
    println!("{}", nama_bank(&faiz));
    println!("{}", nama_bank(&alfira));
}
