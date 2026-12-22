// Cara bayar sebagai teks: salah ketik lolos begitu saja
fn biaya_admin(cara: &str) -> u32 {
    if cara == "tunai" {
        0
    } else if cara == "transfer" {
        2500
    } else {
        0
    }
}

fn main() {
    // salah ketik: "tranfer"
    let admin = biaya_admin("tranfer");
    println!("Admin: Rp{}", admin);
}
