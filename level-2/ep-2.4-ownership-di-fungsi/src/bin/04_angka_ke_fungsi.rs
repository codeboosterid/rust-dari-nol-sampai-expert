// Angka tetap bisa dipakai setelah dikirim
fn kali_dua(x: i32) -> i32 {
    x * 2
}

fn main() {
    let n = 21;
    let hasil = kali_dua(n); // n disalin (Copy)
    println!("{n} -> {hasil}");
}
