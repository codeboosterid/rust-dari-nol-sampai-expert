// Sengaja crash: rekursi tanpa henti bikin meja penuh (stack overflow)
fn hitung(n: u64) -> u64 {
    // memanggil dirinya sendiri tanpa pernah berhenti
    hitung(n + 1) + 1
}

fn main() {
    println!("{}", hitung(0));
}
