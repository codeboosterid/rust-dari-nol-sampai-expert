// Bug diperbaiki dengan kurung, plus Celsius ke Kelvin
fn f_ke_c(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn c_ke_k(c: f64) -> f64 {
    c + 273.15
}

fn main() {
    println!("100 F = {:.1} C", f_ke_c(100.0));
    println!("30 C = {:.2} K", c_ke_k(30.0));
}
