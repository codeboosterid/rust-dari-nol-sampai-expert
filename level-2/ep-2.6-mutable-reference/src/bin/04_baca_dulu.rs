// Selesai membaca dulu, baru mengedit
fn main() {
    let mut dokumen = String::from("Draf");
    let pembaca = &dokumen;
    println!("{pembaca}"); // pembaca selesai di sini
    let editor = &mut dokumen;
    editor.push_str(" + revisi");
    println!("{dokumen}");
}
