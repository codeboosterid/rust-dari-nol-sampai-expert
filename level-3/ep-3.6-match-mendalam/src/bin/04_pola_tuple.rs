// Membongkar tuple: jarak dan berat sekaligus
fn ongkir(jarak_km: u32, berat_kg: u32) -> u32 {
    match (jarak_km, berat_kg) {
        (0, _) => 0,
        (1..=5, 0..=2) => 8000,
        (1..=5, _) => 12000,
        _ => 20000,
    }
}

fn main() {
    println!("Ambil sendiri: Rp{}", ongkir(0, 3));
    println!("Dekat, ringan: Rp{}", ongkir(3, 1));
    println!("Dekat, berat: Rp{}", ongkir(3, 4));
    println!("Jauh: Rp{}", ongkir(12, 1));
}
