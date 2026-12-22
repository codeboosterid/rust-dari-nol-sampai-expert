// parse mengembalikan Result
fn main() {
    for teks in ["20000", "20rb"] {
        let hasil: Result<u32, _> = teks.parse();
        match hasil {
            Ok(uang) => println!("{}: Rp{}", teks, uang),
            Err(e) => println!("{}: gagal, {}", teks, e),
        }
    }
}
