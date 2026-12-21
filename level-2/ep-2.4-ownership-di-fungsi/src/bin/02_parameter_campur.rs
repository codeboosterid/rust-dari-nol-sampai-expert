// String pindah, angka disalin
fn ulang(teks: String, kali: usize) -> String {
    teks.repeat(kali)
}

fn main() {
    let kata = String::from("ha");
    let n = 3;
    let tawa = ulang(kata, n);
    println!("{tawa} ({n} kali)");
    // kata sudah pindah, n masih ada
}
