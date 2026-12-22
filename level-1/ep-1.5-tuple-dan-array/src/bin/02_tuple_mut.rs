// Mengganti isi satu sekat
fn main() {
    let mut profil: (&str, i32, bool) = ("Faiz", 25, true);
    profil.1 = 26; // ganti isi sekat ke-1
    println!("{:?}", profil);
}
