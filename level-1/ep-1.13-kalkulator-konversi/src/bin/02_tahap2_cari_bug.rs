// Tahap 2: membongkar bug f_ke_c dengan dbg!
fn f_ke_c(f: f64) -> f64 {
    dbg!(f - 32.0);
    dbg!(32.0 * 5.0 / 9.0);
    f - 32.0 * 5.0 / 9.0
}

fn main() {
    println!("100 F = {:.1} C", f_ke_c(100.0));
}
