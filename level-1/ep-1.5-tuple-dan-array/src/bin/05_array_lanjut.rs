// [0; 5], mengganti isi, dan membongkar array
fn main() {
    let kosong = [0; 5]; // 5 lubang, semua isinya 0
    let mut skor: [i32; 3] = [10, 20, 30];
    skor[0] = 99; // ganti isi lubang 0
    let [a, b, c] = skor; // bongkar rak
    println!("{:?}", kosong);
    println!("{:?}", skor);
    println!("{a} {b} {c}");
}
