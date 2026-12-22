// Kasir mengetik uang bayar dua kali: "25000" dan "25.000". Lolos compile? Apa yang tercetak?
// Lalu ganti expect dengan match, supaya yang gagal tercetak beserta alasannya.
// Bonus: buang titiknya dulu dengan replace, supaya "25.000" juga terbaca.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
fn main() {
    for teks in ["25000", "25.000"] {
        let bayar: u32 = teks.parse().expect("harus angka");
        println!("Bayar: Rp{}", bayar);
    }
}
