// Satu karakter, termasuk emoji kepiting
fn main() {
    let huruf = 'R'; // kutip satu = satu karakter
    let angka = '7';
    let kepiting = '🦀';
    println!("{huruf} {angka} {kepiting}");
    println!("R huruf? {}", huruf.is_alphabetic());
    println!("7 angka? {}", angka.is_numeric());
    println!("Huruf kecil: {}", huruf.to_ascii_lowercase());
    println!("'a' < 'b'? {}", 'a' < 'b');
}
