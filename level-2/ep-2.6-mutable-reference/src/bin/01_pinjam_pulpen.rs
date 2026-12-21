// Fungsi meminjam pulpen dan mengubah catatan
fn tambah_tanda(teks: &mut String) {
    teks.push_str("!!!"); // boleh mengubah: pegang pulpen
}

fn main() {
    let mut catatan = String::from("Rapat jam 9");
    tambah_tanda(&mut catatan); // pinjamkan pulpennya
    println!("{catatan}");
}
