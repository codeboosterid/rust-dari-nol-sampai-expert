// Kuis: membaca isi amplop dengan .0
struct Rupiah(u64);

fn main() {
    let r = Rupiah(5_000);
    println!("{}", r.0);
}
