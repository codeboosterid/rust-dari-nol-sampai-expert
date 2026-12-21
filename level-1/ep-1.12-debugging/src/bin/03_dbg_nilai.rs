// dbg! mengembalikan nilainya, jadi bisa diselipkan di tengah hitungan
fn main() {
    let harga = 5000;
    let ongkir = 2000;
    let total = dbg!(harga * 2) + ongkir;
    dbg!(total);
}
