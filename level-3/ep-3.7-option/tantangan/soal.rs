// Menu ditambah bakso 12000. Ada pesanan bakso dan mie ayam, harganya dibuka pakai expect.
// Lolos compile? Apa yang tercetak?
// Lalu ganti expect dengan match, supaya mie ayam tercetak "belum ada di menu".
// Bonus: tulis fungsi total (harga x porsi), None kalau menunya tidak ada.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal
fn cari_harga(menu: &str) -> Option<u32> {
    match menu {
        "Soto" => Some(15000),
        "Bakso" => Some(12000),
        "Es teh" => Some(5000),
        _ => None,
    }
}

fn main() {
    for menu in ["Bakso", "Mie ayam"] {
        let harga = cari_harga(menu).expect("menu wajib ada");
        println!("{}: Rp{}", menu, harga);
    }
}
