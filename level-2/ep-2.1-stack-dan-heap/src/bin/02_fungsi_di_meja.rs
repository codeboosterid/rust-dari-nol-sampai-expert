// Variabel fungsi ditaruh di meja, lalu dibereskan
fn kuadrat(x: i32) -> i32 {
    let hasil = x * x;
    hasil
}

fn main() {
    let a = 4;
    let b = kuadrat(a);
    println!("{a} kuadrat = {b}");
}
