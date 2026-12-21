// SENGAJA ERROR (E0308): satu kesalahan memicu laporan di tempat lain.
fn main() {
    let nilai = [90, 85, 77];
    let total: i32 = hitung(nilai);
    println!("{total}");
}

fn hitung(daftar: [i32; 3]) -> i32 {
    let mut jumlah = 0;
    for n in daftar {
        jumlah += n
    }
    jumlah;
}
