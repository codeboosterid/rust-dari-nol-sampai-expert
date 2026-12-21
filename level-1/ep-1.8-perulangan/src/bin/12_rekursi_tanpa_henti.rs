// Sengaja crash: rekursi lupa titik berhenti
fn main() {
    println!("{}", turun(3));
}

fn turun(n: i32) -> i32 {
    turun(n - 1) // lupa titik berhenti
}
