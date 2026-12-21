// Urutan syarat salah: 92 dapat grade C
fn main() {
    let nilai = 92;
    if nilai >= 55 {
        println!("Grade C"); // 92 berhenti di sini!
    } else if nilai >= 85 {
        println!("Grade A");
    } else {
        println!("Grade D");
    }
}
