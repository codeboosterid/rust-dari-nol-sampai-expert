// Impl TryFrom: tarik tunai kelipatan 50 ribu
struct Tarik(u32);

impl TryFrom<u32> for Tarik {
    type Error = String;
    fn try_from(n: u32) -> Result<Tarik, String> {
        if n % 50000 == 0 {
            Ok(Tarik(n))
        } else {
            Err(format!("{} bukan kelipatan 50000", n))
        }
    }
}

fn main() {
    for n in [100000, 75000] {
        match Tarik::try_from(n) {
            Ok(t) => println!("Keluar Rp{}", t.0),
            Err(e) => println!("Ditolak: {}", e),
        }
    }
}
