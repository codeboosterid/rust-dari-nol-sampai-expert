// match yang menghasilkan nilai
fn main() {
    let hari = 6;
    let nama = match hari {
        1 => "Senin",
        2 => "Selasa",
        3 => "Rabu",
        4 => "Kamis",
        5 => "Jumat",
        6 => "Sabtu",
        7 => "Minggu",
        _ => "???",
    };
    println!("Hari ke-{hari}: {nama}");
}
