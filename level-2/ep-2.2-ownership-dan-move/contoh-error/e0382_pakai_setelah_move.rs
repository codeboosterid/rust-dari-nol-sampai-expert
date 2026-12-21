// SENGAJA ERROR (E0382): memakai rumah1 setelah kuncinya pindah.
fn main() {
    let rumah1 = String::from("Jl. Melati 5");
    let rumah2 = rumah1; // kunci pindah ke rumah2
    println!("rumah1: {rumah1}");
    println!("rumah2: {rumah2}");
}
