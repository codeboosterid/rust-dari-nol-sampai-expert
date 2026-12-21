// Cek mode debug atau release. Coba juga dengan --release
fn main() {
    if cfg!(debug_assertions) {
        println!("Mode debug: cek tambahan aktif");
    } else {
        println!("Mode release: siap dipakai pengguna");
    }
}
