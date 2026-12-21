// Jalan, tapi compiler mengingatkan soal nama fungsi
fn main() {
    println!("{}", HitungLuas(4, 5));
}

fn HitungLuas(panjang: i32, lebar: i32) -> i32 {
    panjang * lebar
}
