// Tahap 1: dua fungsi suhu, salah satunya masih ada bug
fn c_ke_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn f_ke_c(f: f64) -> f64 {
    f - 32.0 * 5.0 / 9.0
}

fn main() {
    println!("30 C = {:.1} F", c_ke_f(30.0));
    println!("100 F = {:.1} C", f_ke_c(100.0));
}
