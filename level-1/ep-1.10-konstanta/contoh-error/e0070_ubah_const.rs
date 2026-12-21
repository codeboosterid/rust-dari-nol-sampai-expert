// SENGAJA ERROR (E0070): mengganti isi konstanta.
const PPN_PERSEN: i64 = 11;

fn main() {
    PPN_PERSEN = 12;
    println!("{PPN_PERSEN}");
}
