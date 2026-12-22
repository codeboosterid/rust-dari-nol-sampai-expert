// Hanya String yang bisa tumbuh
fn main() {
    let mut salam = String::from("Halo"); // pemilik, boleh tumbuh
    salam.push_str(", Alfira");
    println!("{salam}");
}
