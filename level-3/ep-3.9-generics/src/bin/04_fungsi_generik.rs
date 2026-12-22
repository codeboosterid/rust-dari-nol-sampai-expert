// Fungsi generik tukar<T>
fn tukar<T>(a: T, b: T) -> (T, T) {
    (b, a)
}

fn main() {
    let (x, y) = tukar(1, 2);
    println!("{} {}", x, y);
    let (p, q) = tukar("Faiz", "Nova");
    println!("{} {}", p, q);
}
