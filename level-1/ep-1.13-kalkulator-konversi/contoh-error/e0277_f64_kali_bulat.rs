// SENGAJA ERROR (E0277): f64 dikali angka bulat.
fn c_ke_f(c: f64) -> f64 {
    c * 9 / 5 + 32
}

fn main() {
    println!("{}", c_ke_f(30.0));
}
