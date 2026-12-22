// Trait generik Bayar<T> dengan dua impl
trait Bayar<T> {
    fn bayar(&self, uang: T) -> String;
}

struct Kasir;

impl Bayar<u32> for Kasir {
    fn bayar(&self, uang: u32) -> String {
        format!("tunai Rp{}", uang)
    }
}

impl Bayar<&str> for Kasir {
    fn bayar(&self, kode: &str) -> String {
        format!("QRIS kode {}", kode)
    }
}

fn main() {
    println!("{}", Kasir.bayar(15000));
    println!("{}", Kasir.bayar("A7"));
}
