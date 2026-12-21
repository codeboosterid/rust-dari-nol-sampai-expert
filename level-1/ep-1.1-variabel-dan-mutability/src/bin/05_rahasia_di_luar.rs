// Perbaikan: variabel dipindah ke luar ruangan
fn main() {
    let rahasia = 42; // pindah ke luar
    {
        println!("Di dalam: {rahasia}");
    }
    println!("Di luar: {rahasia}");
}
