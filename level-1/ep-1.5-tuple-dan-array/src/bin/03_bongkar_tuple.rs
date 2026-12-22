// Membongkar tuple jadi variabel, _ untuk mengabaikan
fn main() {
    let profil = ("Faiz", 30, true);
    let (nama, umur, aktif) = profil; // bongkar bento
    println!("{nama} {umur} {aktif}");
    let (_, _, status) = profil; // _ = abaikan sekat ini
    println!("Status: {status}");
}
