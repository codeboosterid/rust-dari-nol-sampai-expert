// Rata-rata yang salah: programnya jalan, hasilnya keliru
fn main() {
    let nilai = [80, 96, 80];
    let mut total = 0;
    for i in 1..nilai.len() {
        total += nilai[i];
    }
    let rata = total / nilai.len();
    println!("Total: {total}, rata-rata: {rata}");
}
