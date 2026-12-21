// Rata kiri, rata kanan, dan lebar kolom
fn main() {
    // {:<10} rata kiri lebar 10, {:>8} rata kanan lebar 8
    println!("{:*^18}", " STRUK ");
    println!("{:<10}{:>8}", "Kopi", 18000);
    println!("{:<10}{:>8}", "Roti", 12500);
    println!("{:<10}{:>8}", "Air", 4000);
    println!("{:-<18}", "");
    println!("{:<10}{:>8}", "Total", 34500);
}
