// Mengembalikan nilai, dengan dan tanpa return
fn main() {
    let a = luas(4, 5);
    let b = luas_return(4, 5);
    println!("{a} {b}");
    println!("Total: {}", luas(2, 3) + luas(1, 1));
}

fn luas(panjang: i32, lebar: i32) -> i32 {
    panjang * lebar // tanpa titik koma = hasil
}

fn luas_return(panjang: i32, lebar: i32) -> i32 {
    return panjang * lebar;
}
