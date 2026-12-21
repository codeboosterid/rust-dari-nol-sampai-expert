// if yang menghasilkan nilai
fn main() {
    let nilai = 78;
    let status = if nilai >= 70 { "Lulus" } else { "Remedial" };
    println!("Status: {status}");

    let bonus = if nilai >= 90 { 10 } else { 0 };
    println!("Nilai akhir: {}", nilai + bonus);
}
