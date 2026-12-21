// String dibongkar di akhir fungsi
fn buang(_s: String) {
    // kosong: _s di-drop di akhir fungsi
}

fn main() {
    let a = String::from("sampah");
    buang(a); // rumah a dibongkar di sini
    let b = String::from("sampah juga");
    drop(b); // fungsi bawaan, isinya sama
    println!("selesai");
}
