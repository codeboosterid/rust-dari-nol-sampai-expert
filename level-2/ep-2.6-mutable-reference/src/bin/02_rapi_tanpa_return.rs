// Versi rapi Ep 2.4: tidak perlu mengembalikan kunci
fn tambah_tanya(teks: &mut String) {
    teks.push_str(", apa kabar?");
} // tidak perlu return: kuncinya tidak pernah pindah

fn main() {
    let mut pesan = String::from("Halo");
    tambah_tanya(&mut pesan);
    println!("{pesan}");
}
