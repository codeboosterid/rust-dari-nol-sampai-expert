// Mengubah salinan tidak mengubah aslinya
fn main() {
    let asli = String::from("halo");
    let mut salinan = asli.clone();
    salinan.push_str(" dunia"); // cuma salinan yang berubah
    println!("asli   : {asli}");
    println!("salinan: {salinan}");
}
