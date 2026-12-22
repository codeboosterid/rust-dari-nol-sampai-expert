// SENGAJA ERROR (E0308): kuis: Rupiah dimasukkan ke Gram.
struct Rupiah(u64);
struct Gram(u64);

fn main() {
    let g: Gram = Rupiah(5);
}
