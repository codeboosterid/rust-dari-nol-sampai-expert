// SENGAJA ERROR (E0308): memanggil dengan &, bukan &mut.
fn tambah_tanda(teks: &mut String) {
    teks.push_str("!!!");
}

fn main() {
    let mut catatan = String::from("Rapat jam 9");
    tambah_tanda(&catatan);
    println!("{catatan}");
}
