// Membongkar isi amplop dengan pola
#[derive(Debug)]
struct Rupiah(u64);

fn main() {
    let biaya = Rupiah(20_000);
    let Rupiah(angka) = biaya;
    println!("Angkanya: {angka}");
    println!("{:?}", Rupiah(5_000));
}
