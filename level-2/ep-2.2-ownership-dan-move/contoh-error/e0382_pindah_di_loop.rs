// SENGAJA ERROR (E0382): kunci pindah di putaran pertama.
fn main() {
    let pesan = String::from("halo");
    for i in 0..3 {
        let lain = pesan;
        println!("{i}: {lain}");
    }
}
