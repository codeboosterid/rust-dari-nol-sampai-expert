// Isi baru masuk, rumah lama dibongkar
fn main() {
    let mut rumah = String::from("Jl. Melati 5");
    println!("{rumah}");
    rumah = String::from("Jl. Kenanga 9"); // rumah lama di-drop
    println!("{rumah}");
}
