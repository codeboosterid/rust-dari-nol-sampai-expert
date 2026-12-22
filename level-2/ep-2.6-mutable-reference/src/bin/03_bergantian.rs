// Pulpen dipakai bergantian
fn main() {
    let mut dokumen = String::from("Draf");
    let rian = &mut dokumen;
    rian.push_str(" + revisi Rian"); // Rian selesai di sini
    let alfira = &mut dokumen; // pulpen pindah ke Alfira
    alfira.push_str(" + revisi Alfira");
    println!("{dokumen}");
}
