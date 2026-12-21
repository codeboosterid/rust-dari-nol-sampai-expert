// SENGAJA ERROR (E0596): variabelnya sendiri tidak mut.
fn tambah_tanda(teks: &mut String) {
    teks.push_str("!!!");
}

fn main() {
    let catatan = String::from("Rapat jam 9");
    tambah_tanda(&mut catatan);
    println!("{catatan}");
}
