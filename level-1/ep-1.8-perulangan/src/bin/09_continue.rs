// Melewati putaran dengan continue
fn main() {
    for i in 1..=10 {
        if i % 3 != 0 {
            continue; // lewati, langsung angka berikutnya
        }
        println!("{i} kelipatan 3");
    }
}
