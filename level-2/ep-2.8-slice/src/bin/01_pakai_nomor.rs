// Menyimpan posisi sebagai angka: rawan basi
fn panjang_kata_pertama(s: &String) -> usize {
    let mut n = 0;
    for huruf in s.chars() {
        if huruf == ' ' {
            break;
        }
        n += 1;
    }
    n
}

fn main() {
    let mut kalimat = String::from("Rust itu seru");
    let n = panjang_kata_pertama(&kalimat);
    kalimat.clear(); // kalimat dikosongkan
    println!("kalimat: '{kalimat}', kata pertama: {n} huruf");
}
