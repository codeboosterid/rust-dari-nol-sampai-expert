// dbg! di dalam loop membongkar bug-nya
fn main() {
    let nilai = [80, 96, 80];
    let mut total = 0;
    for i in 1..nilai.len() {
        dbg!(i, nilai[i]);
        total += nilai[i];
    }
    println!("Total: {total}");
}
