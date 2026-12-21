// for di array, dan hitung mundur dengan rev
fn main() {
    let nilai = [90, 85, 77];
    let mut total = 0;
    for n in nilai {
        total += n;
    }
    println!("Total: {total}");

    for i in (1..=3).rev() {
        println!("{i}...");
    }
    println!("Meluncur!");
}
