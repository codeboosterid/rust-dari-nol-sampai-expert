// Keluar dari loop bersarang dengan label
fn main() {
    'gedung: for lantai in 1..=3 {
        for kamar in 1..=3 {
            if lantai == 2 && kamar == 2 {
                println!("Ketemu di {lantai}-{kamar}!");
                break 'gedung; // keluar dari SEMUA loop
            }
            println!("Cek kamar {lantai}-{kamar}");
        }
    }
}
