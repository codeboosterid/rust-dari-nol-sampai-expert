// Pulpen dikembalikan saat keluar ruangan
fn main() {
    let mut dokumen = String::from("Draf");
    {
        let rian = &mut dokumen; // pulpen dipakai di ruangan ini
        rian.push_str(" + Rian");
    } // keluar ruangan: pulpen dikembalikan
    let alfira = &mut dokumen;
    alfira.push_str(" + Alfira");
    println!("{dokumen}");
}
