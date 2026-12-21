// Mengubah angka lewat &mut dan *
fn naik(skor: &mut i32) {
    *skor += 10; // buka catatan, ubah isinya
}

fn main() {
    let mut skor = 0;
    naik(&mut skor);
    naik(&mut skor);
    println!("skor: {skor}");
}
