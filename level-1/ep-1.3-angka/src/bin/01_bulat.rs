// Bilangan bulat: i32, u16, i8, u64, dan batasnya
fn main() {
    let umur = 25; // tanpa label: Rust pilih i32
    let tahun: u16 = 2026; // toples u16
    let suhu: i8 = -5; // i = boleh minus
    let penduduk: u64 = 280_000_000; // _ = pemisah ribuan
    println!("{umur} {tahun} {suhu} {penduduk}");
    println!("u8 paling besar: {}", u8::MAX);
    println!("i32 paling besar: {}", i32::MAX);
}
