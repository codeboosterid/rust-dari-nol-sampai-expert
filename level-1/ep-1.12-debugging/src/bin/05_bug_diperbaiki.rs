// Bug diperbaiki: loop mulai dari elemen pertama
fn main() {
    let nilai = [80, 96, 80];
    let mut total = 0;
    for n in nilai {
        total += n;
    }
    let rata = total / nilai.len();
    println!("Total: {total}, rata-rata: {rata}");
}
