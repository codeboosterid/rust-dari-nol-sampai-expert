// SENGAJA ERROR (E0369): dua Rupiah dijumlahkan dengan +.
struct Rupiah(u64);

fn main() {
    let a = Rupiah(15_000);
    let b = Rupiah(20_000);
    let total = a + b;
}
