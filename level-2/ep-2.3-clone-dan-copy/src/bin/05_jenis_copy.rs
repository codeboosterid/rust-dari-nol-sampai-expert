// Jenis yang otomatis disalin (Copy)
fn main() {
    let angka = 7;
    let b = angka;
    let pasangan = (1, true);
    let p2 = pasangan;
    let deret = [1, 2, 3];
    let d2 = deret;
    println!("{angka} {b}");
    println!("{pasangan:?} {p2:?}");
    println!("{deret:?} {d2:?}");
}
