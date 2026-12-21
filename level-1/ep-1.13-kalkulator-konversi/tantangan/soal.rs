// Tantangan: salin dulu src/main.rs ke sini (sudah disalinkan di bawah), lalu kembangkan.
// Tambahkan konversi kilometer ke mil (1 mil = 1.609 km).
// Butuh satu fungsi baru, satu arm baru di `match`, dan satu entri di `JENIS`.
// Hasil untuk 42.195 km harus 26.22 mil.
// Bonus: tambahkan mata uang lain pilihanmu.
//
// Jalankan dari folder episode:
// rustc --edition 2024 tantangan/soal.rs -o soal && ./soal km-mil 42.195
// Kalkulator konversi: suhu dan mata uang (Ep 1.13)
const KURS_USD: f64 = 16_000.0; // contoh kurs, bukan kurs hari ini
const JENIS: [&str; 6] = ["c-f", "f-c", "c-k", "idr-usd", "usd-idr", "tabel"];

fn c_ke_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn f_ke_c(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn c_ke_k(c: f64) -> f64 {
    c + 273.15
}

fn idr_ke_usd(rp: f64) -> f64 {
    rp / KURS_USD
}

fn usd_ke_idr(usd: f64) -> f64 {
    usd * KURS_USD
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        println!("Cara pakai: cargo run -- <jenis> <nilai>");
        println!("Jenis: {}", JENIS.join(", "));
        return;
    }
    let jenis = args[1].as_str();
    let nilai: f64 = args[2].parse().expect("nilai harus angka");
    match jenis {
        "c-f" => println!("{nilai} °C = {:.1} °F", c_ke_f(nilai)),
        "f-c" => println!("{nilai} °F = {:.1} °C", f_ke_c(nilai)),
        "c-k" => println!("{nilai} °C = {:.2} K", c_ke_k(nilai)),
        "idr-usd" => println!("Rp{nilai} = ${:.2}", idr_ke_usd(nilai)),
        "usd-idr" => println!("${nilai} = Rp{:.0}", usd_ke_idr(nilai)),
        "tabel" => {
            for i in 0..=5 {
                let c = i as f64 * nilai;
                println!("{c:>6.1} °C | {:>6.1} °F", c_ke_f(c));
            }
        }
        _ => println!("Jenis '{jenis}' belum dikenal. Pilih: {}", JENIS.join(", ")),
    }
}
