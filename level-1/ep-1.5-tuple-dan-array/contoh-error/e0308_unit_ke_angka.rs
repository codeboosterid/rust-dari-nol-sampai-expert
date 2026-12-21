// SENGAJA ERROR (E0308): hasil println! disimpan sebagai angka.
fn main() {
    let angka: i32 = println!("Halo!");
    println!("{angka}");
}
