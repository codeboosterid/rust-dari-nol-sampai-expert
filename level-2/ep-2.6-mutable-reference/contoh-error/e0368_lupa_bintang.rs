// SENGAJA ERROR (E0368): menambah ke pinjaman, bukan isinya.
fn naik(skor: &mut i32) {
    skor += 10;
}

fn main() {
    let mut skor = 0;
    naik(&mut skor);
    println!("skor: {skor}");
}
