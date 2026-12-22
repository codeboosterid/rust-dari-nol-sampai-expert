// SENGAJA ERROR (E0499): dua pulpen sekaligus.
fn main() {
    let mut dokumen = String::from("Draf");
    let rian = &mut dokumen; // pulpen pertama
    let alfira = &mut dokumen; // pulpen kedua?
    rian.push_str(" + revisi Rian");
    alfira.push_str(" + revisi Alfira");
}
