// SENGAJA ERROR (E0382): kunci mungkin pindah di dalam if.
fn main() {
    let pesan = String::from("halo");
    let angka = 7;
    if angka > 5 {
        let lain = pesan; // mungkin pindah di sini
        println!("{lain}");
    }
    println!("{pesan}");
}
