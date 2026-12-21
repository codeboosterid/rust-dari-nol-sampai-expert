// Sengaja panic: index loop kelewat satu
fn main() {
    let nilai = [90, 85, 77];
    for i in 0..=3 {
        println!("{}", nilai[i]);
    }
}
