// Pilih sendiri: muter balik atau mentok
fn main() {
    let nyawa: u8 = 250;
    println!("{}", nyawa.wrapping_add(10)); // muter balik
    println!("{}", nyawa.saturating_add(10)); // mentok di 255
}
