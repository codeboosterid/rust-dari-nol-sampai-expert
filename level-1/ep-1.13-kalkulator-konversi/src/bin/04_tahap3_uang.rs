// Tahap 3: rupiah dan dolar dengan konstanta kurs
const KURS_USD: f64 = 16_000.0; // contoh kurs, bukan kurs hari ini

fn idr_ke_usd(rp: f64) -> f64 {
    rp / KURS_USD
}

fn usd_ke_idr(usd: f64) -> f64 {
    usd * KURS_USD
}

fn main() {
    println!("Rp75000 = ${:.2}", idr_ke_usd(75_000.0));
    println!("$25 = Rp{:.0}", usd_ke_idr(25.0));
}
