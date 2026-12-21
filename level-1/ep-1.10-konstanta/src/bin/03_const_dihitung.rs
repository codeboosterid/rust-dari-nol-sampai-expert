// Konstanta dihitung saat compile
const DETIK_PER_HARI: u32 = 24 * 60 * 60; // dihitung saat compile

fn main() {
    let hari = 3;
    println!("{hari} hari = {} detik", hari * DETIK_PER_HARI);
}
