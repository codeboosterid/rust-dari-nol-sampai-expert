// Beberapa pola sekaligus dengan |
fn main() {
    let hari = 6;
    let jenis = match hari {
        1 | 2 | 3 | 4 | 5 => "Hari kerja",
        6 | 7 => "Akhir pekan",
        _ => "Tidak valid",
    };
    println!("{jenis}");
}
