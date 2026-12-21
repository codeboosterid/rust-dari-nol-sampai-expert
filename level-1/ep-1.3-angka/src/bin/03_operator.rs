// Tambah, kurang, kali, bagi, sisa bagi
fn main() {
    println!("7 + 2 = {}", 7 + 2);
    println!("7 - 2 = {}", 7 - 2);
    println!("7 * 2 = {}", 7 * 2);
    println!("7 / 2 = {}", 7 / 2); // bulat / bulat
    println!("7.0 / 2.0 = {}", 7.0 / 2.0);
    println!("7 % 2 = {}", 7 % 2); // sisa bagi
    let mut koin = 10;
    koin += 5; // sama dengan koin = koin + 5
    println!("Koin: {koin}");
}
