// Mengembalikan pinjaman yang tadi diterima
fn pertama(teks: &String) -> &String {
    teks // kembalikan pinjaman yang tadi diterima
}

fn main() {
    let judul = String::from("Bumi");
    let p = pertama(&judul);
    println!("{p}");
}
