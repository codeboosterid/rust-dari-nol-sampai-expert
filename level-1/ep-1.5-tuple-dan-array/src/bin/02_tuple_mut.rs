// Mengganti isi satu sekat
fn main() {
    let mut profil: (&str, i32, bool) = ("Faiz", 30, true);
    profil.1 = 31; // ganti isi sekat ke-1
    println!("{:?}", profil);
}
