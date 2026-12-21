// _ ditaruh paling atas: arm lain tidak pernah kebagian
fn main() {
    let hari = 3;
    match hari {
        _ => println!("Hari tidak valid"),
        1 => println!("Senin"),
        3 => println!("Rabu"),
    }
}
