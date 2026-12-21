// Clone di tiap putaran loop
fn main() {
    let pesan = String::from("halo");
    for i in 0..3 {
        let lain = pesan.clone(); // tiap putaran: rumah kembar baru
        println!("{i}: {lain}");
    }
    println!("asli: {pesan}");
}
