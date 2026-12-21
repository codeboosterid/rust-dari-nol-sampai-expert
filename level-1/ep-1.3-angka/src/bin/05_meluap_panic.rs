// Sengaja panic: u8 meluap. Coba juga dengan --release
fn main() {
    let mut nyawa: u8 = 250;
    println!("Nyawa: {nyawa}");
    nyawa += 10; // 260? toples u8 cuma muat 255
    println!("Nyawa: {nyawa}");
}
