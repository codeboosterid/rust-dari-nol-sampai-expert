// SENGAJA ERROR (E0425): memakai variabel setelah ruangannya selesai.
fn main() {
    {
        let rahasia = 42;
        println!("Di dalam: {rahasia}");
    }
    println!("Di luar: {rahasia}");
}
