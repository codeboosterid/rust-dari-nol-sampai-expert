// while selama stok masih ada
fn main() {
    let mut stok = 3;
    while stok > 0 {
        stok -= 1;
        println!("Terjual 1, sisa {stok}");
    }
    println!("Stok habis!");
}
