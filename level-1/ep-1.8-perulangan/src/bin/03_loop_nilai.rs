// break sambil membawa nilai
fn main() {
    let mut n = 1;
    let hasil = loop {
        n *= 2;
        if n > 100 {
            break n; // keluar sambil membawa nilai
        }
    };
    println!("Pertama di atas 100: {hasil}");
}
