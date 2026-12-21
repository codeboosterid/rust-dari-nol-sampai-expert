// Pulpen dipakai bergantian
fn main() {
    let mut dokumen = String::from("Draf");
    let andi = &mut dokumen;
    andi.push_str(" + revisi Andi"); // Andi selesai di sini
    let sari = &mut dokumen; // pulpen pindah ke Sari
    sari.push_str(" + revisi Sari");
    println!("{dokumen}");
}
