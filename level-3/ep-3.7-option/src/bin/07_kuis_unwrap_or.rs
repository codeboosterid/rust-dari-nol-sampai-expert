// Kuis: unwrap_or pada kotak yang berisi
fn main() {
    let alfira: Option<u32> = None;
    let porsi = alfira.unwrap_or(1);
    println!("{} porsi", porsi);
}
