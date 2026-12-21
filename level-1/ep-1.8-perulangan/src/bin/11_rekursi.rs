// Faktorial dengan rekursi
fn main() {
    println!("3! = {}", faktorial(3));
    println!("5! = {}", faktorial(5));
}

fn faktorial(n: u64) -> u64 {
    if n == 0 {
        1 // boneka terkecil: berhenti di sini
    } else {
        n * faktorial(n - 1) // panggil diri sendiri
    }
}
