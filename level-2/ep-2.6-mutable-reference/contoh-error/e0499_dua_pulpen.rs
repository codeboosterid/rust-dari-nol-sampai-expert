// SENGAJA ERROR (E0499): dua pulpen sekaligus.
fn main() {
    let mut dokumen = String::from("Draf");
    let andi = &mut dokumen; // pulpen pertama
    let sari = &mut dokumen; // pulpen kedua?
    andi.push_str(" + revisi Andi");
    sari.push_str(" + revisi Sari");
}
