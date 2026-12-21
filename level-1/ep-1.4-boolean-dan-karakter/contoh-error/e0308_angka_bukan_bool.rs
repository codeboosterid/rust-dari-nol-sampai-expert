// SENGAJA ERROR (E0308): angka dipakai sebagai syarat.
fn main() {
    let saldo = 5000;
    let punya_tiket = true;
    let boleh = saldo && punya_tiket;
    println!("{boleh}");
}
