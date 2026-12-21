// Berapa byte tempat yang dipakai tiap jenis data
use std::mem::size_of;

fn main() {
    // berapa byte tempat yang dipakai tiap jenis data
    println!("i32      : {} byte", size_of::<i32>());
    println!("i64      : {} byte", size_of::<i64>());
    println!("f64      : {} byte", size_of::<f64>());
    println!("bool     : {} byte", size_of::<bool>());
    println!("char     : {} byte", size_of::<char>());
    println!("[i32; 5] : {} byte", size_of::<[i32; 5]>());
}
