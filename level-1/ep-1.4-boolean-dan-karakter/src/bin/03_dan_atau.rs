// Menggabung syarat dengan && dan ||
fn main() {
    let tinggi_cm = 125;
    let punya_tiket = true;
    let umur = 65;
    let boleh_naik = tinggi_cm >= 120 && punya_tiket; // DAN
    let dapat_diskon = umur < 5 || umur >= 60; // ATAU
    println!("Boleh naik? {boleh_naik}");
    println!("Dapat diskon? {dapat_diskon}");
    println!("Belum punya tiket? {}", !punya_tiket); // BUKAN
}
