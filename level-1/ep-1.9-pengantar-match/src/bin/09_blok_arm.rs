// Arm dengan blok {} berisi beberapa baris
fn main() {
    let hari = 6;
    match hari {
        6 | 7 => {
            println!("Akhir pekan!");
            println!("Waktunya istirahat");
        }
        _ => println!("Semangat kerja"),
    }
}
