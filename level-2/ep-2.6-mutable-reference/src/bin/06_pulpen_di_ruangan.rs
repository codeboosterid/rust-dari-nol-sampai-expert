// Pulpen dikembalikan saat keluar ruangan
fn main() {
    let mut dokumen = String::from("Draf");
    {
        let andi = &mut dokumen; // pulpen dipakai di ruangan ini
        andi.push_str(" + Andi");
    } // keluar ruangan: pulpen dikembalikan
    let sari = &mut dokumen;
    sari.push_str(" + Sari");
    println!("{dokumen}");
}
