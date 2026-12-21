// Membandingkan: ==, !=, >, <=
fn main() {
    let umur = 17;
    println!("umur == 17 : {}", umur == 17); // sama dengan
    println!("umur != 17 : {}", umur != 17); // tidak sama
    println!("umur > 18  : {}", umur > 18);
    println!("umur <= 18 : {}", umur <= 18);
    let dewasa = umur >= 18; // hasil perbandingan disimpan
    println!("Dewasa? {dewasa}");
}
