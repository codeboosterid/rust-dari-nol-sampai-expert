// SENGAJA ERROR (E0308): dua argumen beda jenis untuk satu T.
fn tukar<T>(a: T, b: T) -> (T, T) {
    (b, a)
}

fn main() {
    let (x, y) = tukar(5, "lima");
    println!("{} {}", x, y);
}
