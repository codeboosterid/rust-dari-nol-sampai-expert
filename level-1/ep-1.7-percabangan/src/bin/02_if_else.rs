// if dan else
fn main() {
    let umur = 15;
    if umur >= 17 {
        println!("Boleh bikin KTP");
    } else {
        println!("Belum boleh, tunggu {} tahun lagi", 17 - umur);
    }
}
