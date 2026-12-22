// SENGAJA ERROR (E0599): push_str di &str.
fn main() {
    let salam = "Halo";
    salam.push_str(", Alfira");
    println!("{salam}");
}
