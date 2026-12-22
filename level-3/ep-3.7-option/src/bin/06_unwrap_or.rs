// Isi cadangan dengan unwrap_or
fn main() {
    // jumlah porsi boleh tidak diisi
    let huda: Option<u32> = Some(3);
    let alfira: Option<u32> = None;
    println!("Huda: {} porsi", huda.unwrap_or(1));
    println!("Alfira: {} porsi", alfira.unwrap_or(1));
}
