// SENGAJA ERROR (E0425): memakai variabel setelah ruangannya selesai.
fn main() {
    let luar = String::from("luar");
    {
        let dalam = String::from("dalam");
        println!("{luar} dan {dalam}");
    } // dalam di-drop di sini
    println!("{luar}");
    println!("{dalam}");
}
