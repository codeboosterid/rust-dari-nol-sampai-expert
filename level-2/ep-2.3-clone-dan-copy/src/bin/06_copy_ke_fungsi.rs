// Angka dikirim ke fungsi tetap bisa dipakai
fn dobel(x: i32) -> i32 {
    x * 2
}

fn main() {
    let n = 21;
    let hasil = dobel(n); // n disalin ke x
    println!("n masih {n}, hasil {hasil}");
}
