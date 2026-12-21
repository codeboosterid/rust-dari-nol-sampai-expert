// SENGAJA ERROR (E0502): diedit saat masih dibaca.
fn main() {
    let mut dokumen = String::from("Draf");
    let pembaca = &dokumen; // sedang dibaca
    let editor = &mut dokumen; // mau diedit
    editor.push_str(" + revisi");
    println!("{pembaca}");
}
