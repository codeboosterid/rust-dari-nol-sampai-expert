// loop dan break
fn main() {
    let mut putaran = 0;
    loop {
        putaran += 1;
        println!("Putaran {putaran}");
        if putaran == 3 {
            break; // keluar dari lintasan
        }
    }
    println!("Selesai lari");
}
